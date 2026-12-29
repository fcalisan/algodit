//! Board, iş detayı ve fikirlerin model yöntemleri.

use std::time::Duration;

use algodit_core::{
    db::{
        board::{Board, Detail, Edit},
        ideas::{IdeaEdit, IdeaRow, OpenIdea},
        recorder::{Change, Shown},
        search::Search,
        tasks::TaskRow,
    },
    task::Draft,
};
use gpui_kit::Context;

use super::{Connection, Model, today};

/// Yazarken her harf kaydedilmez; bu kadar durunca kaydedilir.
const TYPING_PAUSE: Duration = Duration::from_millis(600);

/// Yazılan kutu: türü ile iş, sütun ya da alan numaraları.
pub type TypedKey = (&'static str, i64, i64);

impl Model {
    pub fn board(&self) -> Option<&Board> {
        self.data.board.as_ref()
    }

    /// Detayı `id` işine ait olarak okunduysa döner.
    pub fn detail(&self, id: i64) -> Option<&Detail> {
        self.data.detail.as_ref().filter(|d| d.task.id == id)
    }

    pub fn idea(&self, id: i64) -> Option<&IdeaRow> {
        self.data.ideas.iter().find(|idea| idea.id == id)
    }

    /// Notu `id` fikrine ait olarak okunduysa döner.
    pub fn open_idea(&self, id: i64) -> Option<&OpenIdea> {
        self.data.idea.as_ref().filter(|idea| idea.id == id)
    }

    /// Bağlantı yoksa `false` döner ve yeniden bağlanmayı dener; yazı kutuda kalmalıdır.
    pub fn add_idea(&mut self, title: String, cx: &mut Context<Self>) -> bool {
        match self.connection {
            Connection::Ready => {
                self.edit(Edit::Idea(IdeaEdit::Add(title)));
                true
            }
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
            this.update(cx, |this, _| this.flush_typed()).ok();
        }));
    }

    /// Yarım hâli de geçerli olan yazıyı kutu bırakılana kadar bekletir.
    pub fn hold(&mut self, edit: Option<Edit>) {
        self.held = edit;
    }

    /// Bekleyen yazıları hemen kaydeder.
    pub fn flush_typed(&mut self) {
        self.typing = None;
        let typed = std::mem::take(&mut self.typed).into_iter();
        for edit in typed.map(|(_, edit)| edit).chain(self.held.take()) {
            self.change(Change::Edit(edit));
        }
    }

    pub fn is_typing(&self) -> bool {
        !self.typed.is_empty() || self.held.is_some()
    }

    /// Penceresi açılan işin ya da fikrin ayrıntısını okutur.
    pub fn show(&mut self, shown: Option<Shown>) {
        self.flush_typed();
        self.change(Change::Show(shown));
    }

    /// Sonuç `data.found` içine gelir. `None` aramayı bırakır.
    pub fn search(&mut self, search: Option<Search>) {
        self.change(Change::Search(search));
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
