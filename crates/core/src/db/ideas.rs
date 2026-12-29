//! Fikirler: ne okunur, ne değişir.

use sqlx::{FromRow, PgPool};

use super::{Error, repeats, run, secs};
use crate::task::Draft;

/// Fikirler listesindeki bir satır.
#[derive(Clone, Debug, FromRow)]
pub struct IdeaRow {
    pub id: i64,
    pub title: String,
    pub has_notes: bool,
    /// Bağlı projeler.
    pub project_ids: Vec<i64>,
}

impl IdeaRow {
    /// Fikir işe çevrilince gideceği proje. Projesi olmayan ya da birden çok
    /// olan fikir projesiz olarak bugüne gider.
    pub fn target(&self) -> Option<i64> {
        match self.project_ids[..] {
            [project] => Some(project),
            _ => None,
        }
    }
}

/// Penceresi açık olan fikir. Başlığı ve projeleri listede durur.
#[derive(Clone, Debug)]
pub struct OpenIdea {
    pub id: i64,
    pub body: String,
    pub tasks: Vec<LinkedTask>,
}

/// Fikrin bağlı olduğu iş.
#[derive(Clone, Debug, FromRow)]
pub struct LinkedTask {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

/// İşe bağlı fikir.
#[derive(Clone, Debug, FromRow)]
pub struct LinkedIdea {
    pub id: i64,
    pub title: String,
}

/// Fikirler ekranından gelen değişiklik.
#[derive(Clone, Debug)]
pub enum IdeaEdit {
    Add(String),
    SetTitle {
        idea: i64,
        title: String,
    },
    SetBody {
        idea: i64,
        body: String,
    },
    SetProject {
        idea: i64,
        project: i64,
        linked: bool,
    },
    SetTask {
        idea: i64,
        task: i64,
        linked: bool,
    },
    /// Notu işe geçirir, sonra fikri siler. İşlerle bağı da silinir.
    ToTask {
        idea: i64,
        draft: Draft,
        project: Option<i64>,
    },
    Delete(i64),
}

/// Yeni fikir üstte durur.
pub async fn all(pool: &PgPool) -> Result<Vec<IdeaRow>, Error> {
    sqlx::query_as(
        "SELECT i.id, i.title, i.body_md <> '' AS has_notes,
                ARRAY(SELECT project_id FROM idea_links
                      WHERE idea_id = i.id AND project_id IS NOT NULL) AS project_ids
         FROM ideas i
         ORDER BY i.created_at DESC, i.id DESC",
    )
    .fetch_all(pool)
    .await
}

pub async fn open(pool: &PgPool, id: i64) -> Result<Option<OpenIdea>, Error> {
    let body = sqlx::query_scalar("SELECT body_md FROM ideas WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let Some(body) = body else {
        return Ok(None);
    };
    let tasks = sqlx::query_as(
        "SELECT t.id, t.title, t.completed_at IS NOT NULL AS done
         FROM idea_links l JOIN tasks t ON t.id = l.task_id
         WHERE l.idea_id = $1 ORDER BY t.id",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(Some(OpenIdea { id, body, tasks }))
}

pub async fn of_task(pool: &PgPool, task: i64) -> Result<Vec<LinkedIdea>, Error> {
    sqlx::query_as(
        "SELECT i.id, i.title
         FROM idea_links l JOIN ideas i ON i.id = l.idea_id
         WHERE l.task_id = $1 ORDER BY i.id",
    )
    .bind(task)
    .fetch_all(pool)
    .await
}

impl IdeaEdit {
    pub(super) async fn apply(&self, pool: &PgPool) -> Result<(), Error> {
        match self {
            Self::Add(title) => run!(pool, "INSERT INTO ideas (title) VALUES ($1)", title),
            Self::SetTitle { idea, title } => {
                run!(
                    pool,
                    "UPDATE ideas SET title = $2 WHERE id = $1",
                    idea,
                    title
                )
            }
            Self::SetBody { idea, body } => {
                run!(
                    pool,
                    "UPDATE ideas SET body_md = $2 WHERE id = $1",
                    idea,
                    body
                )
            }
            Self::SetProject {
                idea,
                project,
                linked: true,
            } => run!(
                pool,
                "INSERT INTO idea_links (idea_id, project_id) VALUES ($1, $2)
                 ON CONFLICT DO NOTHING",
                idea,
                project
            ),
            Self::SetProject { idea, project, .. } => run!(
                pool,
                "DELETE FROM idea_links WHERE idea_id = $1 AND project_id = $2",
                idea,
                project
            ),
            Self::SetTask {
                idea,
                task,
                linked: true,
            } => run!(
                pool,
                "INSERT INTO idea_links (idea_id, task_id) VALUES ($1, $2)
                 ON CONFLICT DO NOTHING",
                idea,
                task
            ),
            Self::SetTask { idea, task, .. } => run!(
                pool,
                "DELETE FROM idea_links WHERE idea_id = $1 AND task_id = $2",
                idea,
                task
            ),
            Self::ToTask {
                idea,
                draft,
                project,
            } => to_task(pool, *idea, draft, *project).await,
            Self::Delete(id) => run!(pool, "DELETE FROM ideas WHERE id = $1", id),
        }
    }
}

/// İş, projenin ilk sütununa; proje yoksa bugüne eklenir. Günü yazılan iş
/// o güne, tekrar eden iş kuralının ilk gününe gider.
async fn to_task(
    pool: &PgPool,
    idea: i64,
    draft: &Draft,
    project: Option<i64>,
) -> Result<(), Error> {
    let (week, month, first) = repeats::columns(draft.repeat);
    let day = first.clone().or(draft.day.map(|day| day.to_string()));
    let mut tx = pool.begin().await?;
    run!(
        &mut *tx,
        "INSERT INTO tasks (title, body_md, estimate_secs, first_estimate_secs, rhythm_id,
                            position, planned_for, project_id, column_id,
                            repeat_days, repeat_month_day, repeat_day)
         SELECT $2, i.body_md, $3, $3, (SELECT id FROM rhythms WHERE name = $4),
                (SELECT coalesce(max(position), 0) + 1 FROM tasks),
                coalesce($9::date, CASE WHEN c.id IS NULL THEN current_date END),
                c.project_id, c.id, $6, $7, $8::date
         FROM ideas i
         LEFT JOIN (SELECT id, project_id FROM board_columns WHERE project_id = $5
                    ORDER BY position, id LIMIT 1) c ON true
         WHERE i.id = $1",
        idea,
        &draft.title,
        draft.estimate.map(secs),
        &draft.rhythm,
        project,
        week,
        month,
        first,
        day,
    )?;
    run!(&mut *tx, "DELETE FROM ideas WHERE id = $1", idea)?;
    tx.commit().await
}
