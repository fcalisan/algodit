//! Tarayıcıdan gelen görselin nereye ekleneceğini soran pencere.

use gpui_kit::{
    Context, Entity, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Styled as _, Subscription, Window, div,
};

use super::{
    CloseOverlay, CloseWindow, ShowDetail, on_main_keys,
    search::{Purpose, SearchBox, SearchEvent},
};
use crate::{
    model::{Model, Place},
    theme::{ActiveSkin as _, Lettering as _},
};

pub struct ImagePlace {
    model: Entity<Model>,
    search: Entity<SearchBox>,
    /// Kutunun dışına tıklanınca da `Esc` bu pencerede kalsın.
    focus: FocusHandle,
    _subscriptions: [Subscription; 3],
}

impl ImagePlace {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = SearchBox::open(&model, Purpose::PlaceImage, window, cx);
        let subscriptions = [
            cx.subscribe_in(&search, window, |this, _, event, window, cx| {
                let place = match event {
                    SearchEvent::Picked(target) => Some(Place::On(*target)),
                    SearchEvent::NewIdea => Some(Place::NewIdea),
                    SearchEvent::Closed => None,
                };
                if let Some(place) = place {
                    this.model
                        .update(cx, |model, cx| model.place_image(place, cx));
                }
                window.remove_window();
            }),
            cx.on_release(|this, cx| this.model.update(cx, |model, _| model.drop_image())),
            // Görsel gelemediyse nedeni yazılır.
            cx.observe(&model, |_, _, cx| cx.notify()),
        ];
        Self {
            model,
            search,
            focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }
}

impl Render for ImagePlace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = cx.skin();
        let frame = div()
            .size_full()
            .text_color(skin.roles.ink)
            .plain(skin)
            .track_focus(&self.focus)
            .on_action(|_: &CloseOverlay, window, _| window.remove_window())
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
            .on_action(|_: &ShowDetail, _, _| {})
            .child(self.search.clone());
        on_main_keys(frame, |_, _, _| {})
    }
}
