//! Board ve iş detayı: ne okunur, ne değişir.

use std::time::Duration;

use jiff::civil::Date;
use sqlx::PgPool;

use super::{
    Error, drawings,
    fields::{self, Values},
    ideas::{self, IdeaEdit, LinkedIdea},
    projects::{self, ColumnRow, ProjectRow, View},
    repeats, run, secs,
    tasks::{self, Subtask, TaskRow},
    vault::VaultEdit,
};
use crate::{
    drawing::Drawing,
    fields::{Field, FieldKind, Value},
    repeat::Repeat,
    task::Draft,
};

/// Açık projenin tamamı. İş sayısı ne olursa olsun aynı sayıda sorguyla okunur.
#[derive(Clone, Debug)]
pub struct Board {
    pub project: ProjectRow,
    pub columns: Vec<ColumnRow>,
    pub cards: Vec<TaskRow>,
    pub fields: Vec<Field>,
    pub values: Values,
}

impl Board {
    pub async fn load(pool: &PgPool, project: ProjectRow) -> Result<Self, Error> {
        let cards = tasks::of_project(pool, project.id).await?;
        let ids: Vec<i64> = cards.iter().map(|card| card.id).collect();
        Ok(Self {
            columns: projects::columns(pool, project.id).await?,
            fields: fields::of_project(pool, project.id).await?,
            values: fields::values(pool, &ids).await?,
            cards,
            project,
        })
    }

    /// Sütunun kartları; `None` "Bitti" sütunudur.
    pub fn cards_in(&self, column: Option<i64>) -> impl Iterator<Item = &TaskRow> {
        self.cards.iter().filter(move |card| match column {
            Some(column) => !card.done && card.column_id == Some(column),
            None => card.done,
        })
    }

    /// Soldan sağa sütunlar, sonda "Bitti".
    pub fn lanes(&self) -> impl Iterator<Item = Option<i64>> {
        let columns = self.columns.iter().map(|column| Some(column.id));
        columns.chain([None])
    }
}

/// Açık iş detayı.
#[derive(Clone, Debug)]
pub struct Detail {
    pub task: TaskRow,
    pub body: String,
    pub subtasks: Vec<Subtask>,
    pub ideas: Vec<LinkedIdea>,
    /// İşin projesinin sütunları ve alanları; projesiz işte boştur.
    pub columns: Vec<ColumnRow>,
    pub fields: Vec<Field>,
    pub values: Values,
}

impl Detail {
    pub async fn load(pool: &PgPool, id: i64) -> Result<Option<Self>, Error> {
        let Some(task) = tasks::find(pool, id).await? else {
            return Ok(None);
        };
        let body = sqlx::query_scalar("SELECT body_md FROM tasks WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        let (columns, fields) = match task.project_id {
            Some(project) => (
                projects::columns(pool, project).await?,
                fields::of_project(pool, project).await?,
            ),
            None => Default::default(),
        };
        Ok(Some(Self {
            body: body.unwrap_or_default(),
            subtasks: tasks::subtasks(pool, id).await?,
            ideas: ideas::of_task(pool, id).await?,
            values: fields::values(pool, &[id]).await?,
            columns,
            fields,
            task,
        }))
    }

    pub fn value(&self, field: i64) -> Option<&Value> {
        self.values.get(&(self.task.id, field))
    }
}

/// Board, detay, fikir ve kasa ekranlarından gelen değişiklik.
#[derive(Clone, Debug)]
pub enum Edit {
    AddProject(String),
    OpenProject(i64),
    RenameProject {
        id: i64,
        name: String,
    },
    SetView {
        id: i64,
        view: View,
    },
    /// Projeyi işleriyle birlikte siler; kazanılan puan kalır.
    DeleteProject(i64),

    AddColumn {
        project: i64,
        name: String,
    },
    RenameColumn {
        id: i64,
        name: String,
    },
    MoveColumnLeft(i64),
    DeleteColumn(i64),

    AddCategory {
        name: String,
        color: i16,
    },
    DeleteCategory(i64),

    AddField {
        project: i64,
        name: String,
        kind: FieldKind,
        options: Vec<String>,
    },
    SetOptions {
        field: i64,
        names: Vec<String>,
    },
    DeleteField(i64),

    AddCard {
        column: i64,
        draft: Draft,
    },
    MoveCard {
        task: i64,
        column: i64,
        before: Option<i64>,
    },
    AddSubtask {
        parent: i64,
        title: String,
    },
    SetTitle {
        task: i64,
        title: String,
    },
    SetBody {
        task: i64,
        body: String,
    },
    SetDrawing {
        id: i64,
        drawing: Drawing,
    },
    /// Notun sonuna ekler.
    AddToBody {
        task: i64,
        text: String,
    },
    SetEstimate {
        task: i64,
        estimate: Option<Duration>,
    },
    SetRhythm {
        task: i64,
        rhythm: Option<i64>,
    },
    /// Projesiz işin günü silinmez, bugüne çekilir.
    SetDay {
        task: i64,
        day: Option<Date>,
    },
    SetRepeat {
        task: i64,
        repeat: Option<Repeat>,
    },
    SetCategory {
        task: i64,
        category: Option<i64>,
    },
    SetProject {
        task: i64,
        project: Option<i64>,
    },
    SetValue {
        task: i64,
        field: i64,
        value: Option<Value>,
    },

    Idea(IdeaEdit),
    Vault(VaultEdit),
}

impl Edit {
    pub(super) async fn apply(&self, pool: &PgPool) -> Result<(), Error> {
        match self {
            Self::AddProject(name) => projects::add(pool, name).await,
            Self::OpenProject(id) => {
                run!(
                    pool,
                    "UPDATE projects SET opened_at = now() WHERE id = $1",
                    id
                )
            }
            Self::RenameProject { id, name } => {
                run!(
                    pool,
                    "UPDATE projects SET name = $2 WHERE id = $1",
                    id,
                    name
                )
            }
            Self::SetView { id, view } => projects::set_view(pool, *id, *view).await,
            Self::DeleteProject(id) => run!(pool, "DELETE FROM projects WHERE id = $1", id),

            Self::AddColumn { project, name } => projects::add_column(pool, *project, name).await,
            Self::RenameColumn { id, name } => run!(
                pool,
                "UPDATE board_columns SET name = $2 WHERE id = $1",
                id,
                name
            ),
            Self::MoveColumnLeft(id) => projects::move_column_left(pool, *id).await,
            Self::DeleteColumn(id) => projects::delete_column(pool, *id).await,

            Self::AddCategory { name, color } => projects::add_category(pool, name, *color).await,
            Self::DeleteCategory(id) => run!(pool, "DELETE FROM categories WHERE id = $1", id),

            Self::AddField {
                project,
                name,
                kind,
                options,
            } => fields::add(pool, *project, name, *kind, options).await,
            Self::SetOptions { field, names } => fields::set_options(pool, *field, names).await,
            Self::DeleteField(id) => run!(pool, "DELETE FROM fields WHERE id = $1", id),

            Self::AddCard { column, draft } => tasks::add(pool, draft, Some(*column)).await,
            Self::MoveCard {
                task,
                column,
                before,
            } => tasks::move_to(pool, *task, *column, *before).await,
            // Alt işin alt işi olmaz.
            Self::AddSubtask { parent, title } => run!(
                pool,
                "INSERT INTO tasks (title, parent_id, position)
                 SELECT $2, id, (SELECT coalesce(max(position), 0) + 1 FROM tasks)
                 FROM tasks WHERE id = $1 AND parent_id IS NULL",
                parent,
                title,
            ),
            Self::SetTitle { task, title } => {
                run!(
                    pool,
                    "UPDATE tasks SET title = $2 WHERE id = $1",
                    task,
                    title
                )
            }
            Self::SetBody { task, body } => {
                run!(
                    pool,
                    "UPDATE tasks SET body_md = $2 WHERE id = $1",
                    task,
                    body
                )
            }
            Self::SetDrawing { id, drawing } => drawings::save(pool, *id, drawing).await,
            Self::AddToBody { task, text } => run!(
                pool,
                "UPDATE tasks SET body_md = concat_ws(E'\n\n', nullif(rtrim(body_md, E'\n'), ''), $2)
                 WHERE id = $1",
                task,
                text
            ),
            Self::SetEstimate { task, estimate } => run!(
                pool,
                "UPDATE tasks SET estimate_secs = $2, first_estimate_secs = $2 WHERE id = $1",
                task,
                estimate.map(secs),
            ),
            Self::SetRhythm { task, rhythm } => run!(
                pool,
                "UPDATE tasks SET rhythm_id = $2 WHERE id = $1",
                task,
                rhythm
            ),
            Self::SetDay { task, day } => run!(
                pool,
                "UPDATE tasks
                 SET planned_for = CASE WHEN $2::date IS NULL AND project_id IS NULL
                                        THEN current_date ELSE $2::date END
                 WHERE id = $1",
                task,
                day.map(|day| day.to_string()),
            ),
            Self::SetRepeat { task, repeat } => repeats::set(pool, *task, *repeat).await,
            Self::SetCategory { task, category } => run!(
                pool,
                "UPDATE tasks SET category_id = $2 WHERE id = $1",
                task,
                category
            ),
            Self::SetProject { task, project } => tasks::set_project(pool, *task, *project).await,
            Self::SetValue { task, field, value } => {
                fields::set_value(pool, *task, *field, value.as_ref()).await
            }

            Self::Idea(edit) => edit.apply(pool).await,
            Self::Vault(edit) => edit.apply(pool).await,
        }
    }
}
