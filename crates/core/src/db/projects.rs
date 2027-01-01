//! Projeler, sütunlar ve kategoriler.

use sqlx::{FromRow, PgPool};

use super::{Error, run};

/// Yeni projenin sütunları. "Bitti" her projede kendiliğinden vardır.
const FIRST_COLUMNS: [&str; 2] = ["Yapılacak", "Yapılıyor"];

#[derive(Clone, Debug, FromRow)]
pub struct ProjectRow {
    pub id: i64,
    pub name: String,
    view: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Board,
    List,
}

impl ProjectRow {
    pub fn view(&self) -> View {
        if self.view == "list" {
            View::List
        } else {
            View::Board
        }
    }
}

#[derive(Clone, Debug, FromRow)]
pub struct ColumnRow {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, FromRow)]
pub struct CategoryRow {
    pub id: i64,
    pub name: String,
    /// Temadaki etiket renginin sırası.
    pub color: i16,
}

/// Projeler ada göre; ikinci değer en son açılan projedir.
pub async fn all(pool: &PgPool) -> Result<(Vec<ProjectRow>, Option<i64>), Error> {
    let projects = sqlx::query_as("SELECT id, name, view FROM projects ORDER BY lower(name), id")
        .fetch_all(pool)
        .await?;
    let open = sqlx::query_scalar("SELECT id FROM projects ORDER BY opened_at DESC, id LIMIT 1")
        .fetch_optional(pool)
        .await?;
    Ok((projects, open))
}

pub async fn columns(pool: &PgPool, project: i64) -> Result<Vec<ColumnRow>, Error> {
    sqlx::query_as("SELECT id, name FROM board_columns WHERE project_id = $1 ORDER BY position, id")
        .bind(project)
        .fetch_all(pool)
        .await
}

/// Projedeki bütün işlerin ve bitenlerin sayısı.
pub async fn progress(pool: &PgPool, project: i64) -> Result<(i64, i64), Error> {
    sqlx::query_as("SELECT count(*), count(completed_at) FROM tasks WHERE project_id = $1")
        .bind(project)
        .fetch_one(pool)
        .await
}

pub async fn categories(pool: &PgPool) -> Result<Vec<CategoryRow>, Error> {
    sqlx::query_as("SELECT id, name, color FROM categories ORDER BY lower(name), id")
        .fetch_all(pool)
        .await
}

pub async fn add(pool: &PgPool, name: &str) -> Result<(), Error> {
    run!(
        pool,
        "WITH project AS (INSERT INTO projects (name) VALUES ($1) RETURNING id)
         INSERT INTO board_columns (project_id, name, position)
         SELECT project.id, c.name, c.position
         FROM project, unnest($2::text[]) WITH ORDINALITY AS c (name, position)",
        name,
        &FIRST_COLUMNS[..],
    )
}

pub async fn set_view(pool: &PgPool, id: i64, view: View) -> Result<(), Error> {
    let view = match view {
        View::Board => "board",
        View::List => "list",
    };
    run!(
        pool,
        "UPDATE projects SET view = $2 WHERE id = $1",
        id,
        view
    )
}

pub async fn add_column(pool: &PgPool, project: i64, name: &str) -> Result<(), Error> {
    run!(
        pool,
        "INSERT INTO board_columns (project_id, name, position)
         SELECT $1, $2, coalesce(max(position), 0) + 1
         FROM board_columns WHERE project_id = $1",
        project,
        name,
    )
}

/// Sütunu soldaki komşusuyla değiştirir.
pub async fn move_column_left(pool: &PgPool, id: i64) -> Result<(), Error> {
    run!(
        pool,
        "WITH me AS (SELECT * FROM board_columns WHERE id = $1),
              other AS (
                  SELECT c.* FROM board_columns c, me
                  WHERE c.project_id = me.project_id AND c.position < me.position
                  ORDER BY c.position DESC LIMIT 1)
         UPDATE board_columns c
         SET position = CASE c.id WHEN me.id THEN other.position ELSE me.position END
         FROM me, other
         WHERE c.id IN (me.id, other.id)",
        id,
    )
}

/// Sütunun işleri projenin ilk sütununa geçer. Son sütun silinmez.
pub async fn delete_column(pool: &PgPool, id: i64) -> Result<(), Error> {
    let mut tx = pool.begin().await?;
    let heir: Option<i64> = sqlx::query_scalar(
        "SELECT o.id FROM board_columns c
         JOIN board_columns o ON o.project_id = c.project_id AND o.id <> c.id
         WHERE c.id = $1 ORDER BY o.position, o.id LIMIT 1",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(heir) = heir else {
        return Ok(());
    };
    run!(
        &mut *tx,
        "UPDATE tasks SET column_id = $2 WHERE column_id = $1",
        id,
        heir,
    )?;
    run!(&mut *tx, "DELETE FROM board_columns WHERE id = $1", id)?;
    tx.commit().await
}

/// Aynı adla yeniden eklenen kategorinin rengi değişir.
pub async fn add_category(pool: &PgPool, name: &str, color: i16) -> Result<(), Error> {
    run!(
        pool,
        "INSERT INTO categories (name, color) VALUES ($1, $2)
         ON CONFLICT (name) DO UPDATE SET color = EXCLUDED.color",
        name,
        color,
    )
}
