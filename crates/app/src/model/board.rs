//! Board, iş detayı ve fikirlerin model yöntemleri.

use std::time::Duration;

use algodit_core::{
    db::{
        board::{Board, Detail, Edit},
        ideas::{IdeaEdit, IdeaRow, OpenIdea},
        recorder::{Change, Opened, Shown},
        search::Search,
        tasks::TaskRow,
    },
    task::Draft,
};
use gpui_kit::{Context, EntityId};

use super::{Connection, Model, today};

/// Yazarken her harf kaydedilmez; bu kadar durunca kaydedilir.
const TYPING_PAUSE: Duration = Duration::from_millis(600);

/// Yazılan kutu: türü ile iş, sütun ya da alan numaraları.
pub type TypedKey = (&'static str, i64, i64);

impl Model {
    pub fn board(&self) -> Option<&Board> {
        self.data.board.as_ref()
    }

    fn opened(&self) -> impl Iterator<Item = &Opened> {
        let opened = self.data.opened.iter();
        opened.filter_map(|(_, opened)| opened.as_ref())
    }

    /// Penceresi açık olan işin ayrıntısı; henüz okunmadıysa boştur.
    pub fn detail(&self, id: i64) -> Option<&Detail> {
        self.opened().find_map(|opened| match opened {
            Opened::Task(detail) if detail.task.id == id => Some(&**detail),
            _ => None,
        })
    }

    pub fn idea(&self, id: i64) -> Option<&IdeaRow> {
        self.data.ideas.iter().find(|idea| idea.id == id)
    }

    /// Penceresi açık olan fikrin notu ve işleri.
    pub fn open_idea(&self, id: i64) -> Option<&OpenIdea> {
        self.opened().find_map(|opened| match opened {
            Opened::Idea(idea) if idea.id == id => Some(idea),
            _ => None,
        })
    }

    /// Özellikleri açık olan proje. Board'da açık olandan başkası olabilir.
    pub fn open_project(&self, id: i64) -> Option<&Board> {
        self.opened().find_map(|opened| match opened {
            Opened::Project(board) if board.project.id == id => Some(&**board),
            _ => None,
        })
    }

    /// Penceresi açıkken silindi ya da işe çevrildi mi?
    pub fn is_gone(&self, shown: Shown) -> bool {
        let mut opened = self.data.opened.iter();
        opened.any(|(other, opened)| *other == shown && opened.is_none())
    }

    /// Bağlantı yoksa `false` döner ve yeniden bağlanmayı dener; yazı kutuda kalmalıdır.
    pub fn add_idea(&mut self, title: String, cx: &mut Context<Self>) -> bool {
        let is_ready = self.is_ready(cx);
        if is_ready {
            self.edit(Edit::Idea(IdeaEdit::Add(title)));
        }
        is_ready
    }

    /// Veritabanına yazılabilir mi? Bağlantı kopuksa yeniden bağlanmayı dener.
    pub(super) fn is_ready(&mut self, cx: &mut Context<Self>) -> bool {
        match self.connection {
            Connection::Ready => true,
            Connection::Connecting => false,
            Connection::Failed(_) => {
                self.connect(cx);
                false
            }
        }
    }

    /// `title` hızlı ekleme satırı gibi okunur: `Rapor yaz 40dk` süresiyle iş
    /// olur. Boş başlıkta hiçbir şey yapmaz.
    pub fn idea_to_task(&mut self, id: i64, title: &str) {
        let (Some(idea), Some(draft)) = (self.idea(id), self.parse(title)) else {
            return;
        };
        let edit = IdeaEdit::ToTask {
            idea: id,
            draft,
            project: idea.target(),
        };
        self.edit(Edit::Idea(edit));
    }

    /// İşi okunmuş bütün listelerde arar.
    pub fn task(&self, id: i64) -> Option<&TaskRow> {
        let cards = self.board().map_or(&[][..], |board| &board.cards);
        let detail = self.detail(id).map(|detail| &detail.task);
        let all = self.data.all.iter().flatten();
        let mut read = self.data.tasks.iter().chain(all).chain(cards).chain(detail);
        read.find(|task| task.id == id)
    }

    pub fn edit(&mut self, edit: Edit) {
        self.flush_typed();
        self.change(Change::Edit(edit));
    }

    /// Yazılmakta olan kutunun kaydını biraz bekletir; sonra yalnızca son hâli yazılır.
    pub fn edit_typed(&mut self, key: TypedKey, edit: Edit, cx: &mut Context<Self>) {
        self.typed.retain(|(other, _)| *other != key);
        self.typed.push((key, edit));
        self.typing = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TYPING_PAUSE).await;
            this.update(cx, |this, _| this.write_typed()).ok();
        }));
    }

    /// Yarım hâli de geçerli olan yazıyı kutu bırakılana kadar bekletir.
    pub fn hold(&mut self, key: TypedKey, edit: Option<Edit>) {
        self.held.retain(|(other, _)| *other != key);
        self.held.extend(edit.map(|edit| (key, edit)));
    }

    /// Bekleyen yazıları hemen kaydeder.
    pub fn flush_typed(&mut self) {
        self.write_typed();
        for (_, edit) in std::mem::take(&mut self.held) {
            self.change(Change::Edit(edit));
        }
    }

    pub(super) fn write_typed(&mut self) {
        self.typing = None;
        for (_, edit) in std::mem::take(&mut self.typed) {
            self.change(Change::Edit(edit));
        }
    }

    pub fn is_typing(&self) -> bool {
        !self.typed.is_empty() || !self.held.is_empty()
    }

    /// Penceresi açılanın ayrıntısını okutur; kapanana kadar tazelenir.
    pub fn show(&mut self, shown: Shown) {
        if !self.shown.contains(&shown) {
            self.shown.push(shown);
            self.change(Change::Show(self.shown.clone()));
        }
    }

    /// Penceresi kapandı: yazılanlar kaydedilir, ayrıntı artık okunmaz.
    pub fn hide(&mut self, shown: Shown) {
        self.flush_typed();
        self.shown.retain(|other| *other != shown);
        // Hemen yeniden açılırsa eski not görünmesin.
        self.data.opened.retain(|(other, _)| *other != shown);
        self.change(Change::Show(self.shown.clone()));
    }

    /// Aynı anda tek arama vardır: yenisi başlayınca öteki arama kapanır.
    pub fn begin_search(&mut self, searcher: EntityId, cx: &mut Context<Self>) {
        self.searcher = Some(searcher);
        cx.notify();
    }

    pub fn is_searching(&self, searcher: EntityId) -> bool {
        self.searcher == Some(searcher)
    }

    pub fn end_search(&mut self, searcher: EntityId) {
        if self.is_searching(searcher) {
            self.searcher = None;
            self.change(Change::Search(None));
        }
    }

    /// Sonuç `data.found` içine gelir.
    pub fn search(&mut self, search: Search) {
        self.change(Change::Search(Some(search)));
    }

    /// Pencerenin boyutu, aynı türden sonraki pencere için hatırlanır.
    pub fn keep_size(&mut self, shown: Shown, size: [f32; 2]) {
        let mut settings = self.data.settings.clone();
        let sizes = &mut settings.windows;
        let kept = match shown {
            Shown::Task(_) => &mut sizes.task,
            Shown::Idea(_) => &mut sizes.idea,
            Shown::Project(_) => &mut sizes.project,
        };
        if *kept != Some(size) {
            *kept = Some(size);
            self.store_settings(settings);
        }
    }

    pub fn add_card(&mut self, column: i64, draft: Draft) {
        self.edit(Edit::AddCard { column, draft });
    }

    /// Kartı `column` sütununda `before` kartının önüne koyar. `None` "Bitti"dir.
    pub fn move_card(
        &mut self,
        task: i64,
        column: Option<i64>,
        before: Option<i64>,
        cx: &mut Context<Self>,
    ) {
        let done = self.task(task).is_some_and(|task| task.done);
        // Süren iş sürüklenince de sayaç doğru kapansın diye aynı yoldan geçer.
        if done != column.is_none() {
            self.toggle_done(task, cx);
        }
        if let Some(column) = column
            && before != Some(task)
        {
            self.edit(Edit::MoveCard {
                task,
                column,
                before,
            });
        }
    }

    pub fn set_subtask_done(&mut self, task_id: i64, done: bool) {
        self.flush_typed();
        self.change(Change::SetDone { task_id, done });
    }

    /// Üzerinde çalışılan işin projesi silinemez.
    pub fn can_delete_project(&self, project: i64) -> bool {
        let active = self.active.as_ref().and_then(|a| self.task(a.task_id));
        active.is_none_or(|task| task.project_id != Some(project))
    }

    /// Başlayan iş bugünün listesinde de görünür.
    pub(super) fn plan_for_today(&mut self, task: i64) {
        let today = today();
        let planned = self.task(task).and_then(TaskRow::planned_for);
        if planned.is_none_or(|day| day > today) {
            self.edit(Edit::SetDay {
                task,
                day: Some(today),
            });
        }
    }
}
