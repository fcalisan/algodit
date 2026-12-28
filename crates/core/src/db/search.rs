//! Başlıkta ve notta arama: işler, fikirler, projeler.

use sqlx::{FromRow, PgPool};

use super::Error;

const MAX_HITS: i32 = 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Search {
    pub text: String,
    /// Fikre iş bağlarken yalnızca işler aranır.
    pub only_tasks: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Task(i64),
    Idea(i64),
    Project(i64),
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub target: Target,
    pub title: String,
    /// İşin projesi.
    pub project: Option<String>,
    pub done: bool,
}

/// Bir aramanın sonucu. Yazarken eski sonuç sonradan gelebilir, o yüzden neyin
/// arandığını da söyler.
#[derive(Clone, Debug)]
pub struct Found {
    pub search: Search,
    pub hits: Vec<Hit>,
}

const OPEN_TASK: i32 = 0;
const IDEA: i32 = 1;
const PROJECT: i32 = 2;
const DONE_TASK: i32 = 3;

#[derive(FromRow)]
struct Row {
    kind: i32,
    id: i64,
    title: String,
    project: Option<String>,
}

/// Önce başlığında, sonra yalnızca notunda geçenler. İkisi de açık iş, fikir,
/// proje, biten iş sırasındadır; yenisi üstte durur. Alt işler aranmaz.
///
/// Türkçe büyük harfler elle çevrilir ve `ı` ile `i` aynı sayılır: `ışık`
/// yazınca `IŞIK`, `api` yazınca `API` da bulunur.
pub async fn find(pool: &PgPool, search: &Search) -> Result<Found, Error> {
    let mut hits = Vec::new();
    if !search.text.trim().is_empty() {
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT a.kind, a.id, a.title, a.project
             FROM (
                 SELECT CASE WHEN t.completed_at IS NULL THEN $3 ELSE $6 END,
                        t.id, t.title, t.body_md, p.name,
                        coalesce(t.completed_at, t.created_at)
                 FROM tasks t
                 LEFT JOIN projects p ON p.id = t.project_id
                 WHERE t.parent_id IS NULL
                 UNION ALL
                 SELECT $4, id, title, body_md, NULL, created_at FROM ideas WHERE NOT $2
                 UNION ALL
                 SELECT $5, id, name, '', NULL, created_at FROM projects WHERE NOT $2
             ) a (kind, id, title, body, project, time)
             CROSS JOIN lower(translate($1, 'IİıÇĞÖŞÜ', 'iiiçğöşü')) wanted
             CROSS JOIN LATERAL (
                 SELECT strpos(lower(translate(a.title, 'IİıÇĞÖŞÜ', 'iiiçğöşü')), wanted) > 0,
                        strpos(lower(translate(a.body, 'IİıÇĞÖŞÜ', 'iiiçğöşü')), wanted) > 0
             ) m (in_title, in_body)
             WHERE m.in_title OR m.in_body
             ORDER BY m.in_title DESC, a.kind, a.time DESC, a.id DESC
             LIMIT $7",
        )
        .bind(search.text.trim())
        .bind(search.only_tasks)
        .bind(OPEN_TASK)
        .bind(IDEA)
        .bind(PROJECT)
        .bind(DONE_TASK)
        .bind(MAX_HITS)
        .fetch_all(pool)
        .await?;
        hits.extend(rows.into_iter().map(|row| Hit {
            target: match row.kind {
                IDEA => Target::Idea(row.id),
                PROJECT => Target::Project(row.id),
                _ => Target::Task(row.id),
            },
            title: row.title,
            project: row.project,
            done: row.kind == DONE_TASK,
        }));
    }
    Ok(Found {
        search: search.clone(),
        hits,
    })
}
