//! Fikirler: ne okunur, ne değişir.

use sqlx::{FromRow, PgPool};

use super::{Error, run, secs};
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

/// Penceresi açık olan fikir. Başlığı ve bağları listede durur.
#[derive(Clone, Debug, FromRow)]
pub struct OpenIdea {
    pub id: i64,
    pub body: String,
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
    /// Notu işe geçirir, sonra fikri siler.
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
    sqlx::query_as("SELECT id, body_md AS body FROM ideas WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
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
            Self::ToTask {
                idea,
                draft,
                project,
            } => to_task(pool, *idea, draft, *project).await,
            Self::Delete(id) => run!(pool, "DELETE FROM ideas WHERE id = $1", id),
        }
    }
}

/// İş, projenin ilk sütununa; proje yoksa bugüne eklenir.
async fn to_task(
    pool: &PgPool,
    idea: i64,
    draft: &Draft,
    project: Option<i64>,
) -> Result<(), Error> {
    let mut tx = pool.begin().await?;
    run!(
        &mut *tx,
        "INSERT INTO tasks (title, body_md, estimate_secs, rhythm_id, position,
                            planned_for, project_id, column_id)
         SELECT $2, i.body_md, $3, (SELECT id FROM rhythms WHERE name = $4),
                (SELECT coalesce(max(position), 0) + 1 FROM tasks),
                CASE WHEN c.id IS NULL THEN current_date END, c.project_id, c.id
         FROM ideas i
         LEFT JOIN (SELECT id, project_id FROM board_columns WHERE project_id = $5
                    ORDER BY position, id LIMIT 1) c ON true
         WHERE i.id = $1",
        idea,
        &draft.title,
        draft.estimate.map(secs),
        &draft.rhythm,
        project,
    )?;
    run!(&mut *tx, "DELETE FROM ideas WHERE id = $1", idea)?;
    tx.commit().await
}
