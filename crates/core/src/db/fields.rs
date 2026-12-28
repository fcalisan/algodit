//! Özel alanlar, seçenekleri ve işlerdeki değerleri.

use std::collections::HashMap;

use sqlx::{FromRow, PgPool};

use super::{Error, run};
use crate::fields::{Choice, Field, FieldKind, Value, plan_options};

/// İş ve alan numarasından değere.
pub type Values = HashMap<(i64, i64), Value>;

#[derive(FromRow)]
struct FieldRow {
    id: i64,
    name: String,
    kind: String,
    min_value: Option<f64>,
    max_value: Option<f64>,
}

impl FieldRow {
    fn kind(&self) -> FieldKind {
        match self.kind.as_str() {
            "number" => FieldKind::Number,
            "date" => FieldKind::Date,
            "flag" => FieldKind::Flag,
            "select" => FieldKind::Select,
            "multi" => FieldKind::MultiSelect,
            "range" => FieldKind::Range {
                min: self.min_value.unwrap_or(0.0),
                max: self.max_value.unwrap_or(1.0),
            },
            _ => FieldKind::Text,
        }
    }
}

/// Alanlar ve seçenekleri, iki sorguda.
pub async fn of_project(pool: &PgPool, project: i64) -> Result<Vec<Field>, Error> {
    let rows: Vec<FieldRow> = sqlx::query_as(
        "SELECT id, name, kind, min_value, max_value
         FROM fields WHERE project_id = $1 ORDER BY position, id",
    )
    .bind(project)
    .fetch_all(pool)
    .await?;
    let options: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT o.field_id, o.id, o.name
         FROM field_options o JOIN fields f ON f.id = o.field_id
         WHERE f.project_id = $1 ORDER BY o.position, o.id",
    )
    .bind(project)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Field {
            kind: row.kind(),
            options: options
                .iter()
                .filter(|(field, ..)| *field == row.id)
                .map(|(_, id, name)| Choice {
                    id: *id,
                    name: name.clone(),
                })
                .collect(),
            id: row.id,
            name: row.name,
        })
        .collect())
}

type ValueRow = (
    i64,
    i64,
    Option<String>,
    Option<f64>,
    Option<String>,
    Option<bool>,
);

/// Verilen işlerin bütün değerleri, iş sayısından bağımsız iki sorguda.
pub async fn values(pool: &PgPool, tasks: &[i64]) -> Result<Values, Error> {
    let plain: Vec<ValueRow> = sqlx::query_as(
        "SELECT task_id, field_id, text_value, number_value, date_value::text, flag_value
         FROM field_values WHERE task_id = ANY($1)",
    )
    .bind(tasks)
    .fetch_all(pool)
    .await?;
    let chosen: Vec<(i64, i64, Vec<i64>)> = sqlx::query_as(
        "SELECT task_id, field_id, array_agg(option_id)
         FROM field_value_options WHERE task_id = ANY($1) GROUP BY task_id, field_id",
    )
    .bind(tasks)
    .fetch_all(pool)
    .await?;

    let plain = plain
        .into_iter()
        .filter_map(|(task, field, text, number, day, flag)| {
            let value = text
                .map(Value::Text)
                .or(number.map(Value::Number))
                .or(day.and_then(|day| day.parse().ok()).map(Value::Date))
                .or(flag.map(Value::Flag))?;
            Some(((task, field), value))
        });
    let chosen = chosen
        .into_iter()
        .map(|(task, field, options)| ((task, field), Value::Options(options)));
    Ok(plain.chain(chosen).collect())
}

pub async fn add(
    pool: &PgPool,
    project: i64,
    name: &str,
    kind: FieldKind,
    options: &[String],
) -> Result<(), Error> {
    let (min, max) = match kind {
        FieldKind::Range { min, max } => (Some(min), Some(max)),
        _ => (None, None),
    };
    run!(
        pool,
        "WITH field AS (
             INSERT INTO fields (project_id, name, kind, min_value, max_value, position)
             SELECT $1, $2, $3, $4, $5, coalesce(max(position), 0) + 1
             FROM fields WHERE project_id = $1
             RETURNING id)
         INSERT INTO field_options (field_id, name, position)
         SELECT field.id, o.name, o.position
         FROM field, unnest($6::text[]) WITH ORDINALITY AS o (name, position)",
        project,
        name,
        kind.code(),
        min,
        max,
        options,
    )
}

/// Seçenek listesini yeniden yazar; adı değişen seçenek işlerde seçili kalır.
pub async fn set_options(pool: &PgPool, field: i64, names: &[String]) -> Result<(), Error> {
    let mut tx = pool.begin().await?;
    let old: Vec<(i64, String)> =
        sqlx::query_as("SELECT id, name FROM field_options WHERE field_id = $1 ORDER BY position")
            .bind(field)
            .fetch_all(&mut *tx)
            .await?;
    let old: Vec<_> = old
        .into_iter()
        .map(|(id, name)| Choice { id, name })
        .collect();
    let plan = plan_options(&old, names);
    run!(
        &mut *tx,
        "DELETE FROM field_options WHERE id = ANY($1)",
        plan.delete,
    )?;
    for (place, (id, name)) in plan.keep.iter().enumerate() {
        let place = place as f64;
        match id {
            Some(id) => run!(
                &mut *tx,
                "UPDATE field_options SET name = $2, position = $3 WHERE id = $1",
                id,
                name,
                place,
            )?,
            None => run!(
                &mut *tx,
                "INSERT INTO field_options (field_id, name, position) VALUES ($1, $2, $3)",
                field,
                name,
                place,
            )?,
        }
    }
    tx.commit().await
}

/// Değeri yazar; `None` siler.
pub async fn set_value(
    pool: &PgPool,
    task: i64,
    field: i64,
    value: Option<&Value>,
) -> Result<(), Error> {
    let mut tx = pool.begin().await?;
    run!(
        &mut *tx,
        "DELETE FROM field_values WHERE task_id = $1 AND field_id = $2",
        task,
        field,
    )?;
    run!(
        &mut *tx,
        "DELETE FROM field_value_options WHERE task_id = $1 AND field_id = $2",
        task,
        field,
    )?;
    match value {
        None => {}
        Some(Value::Options(options)) => run!(
            &mut *tx,
            "INSERT INTO field_value_options (task_id, field_id, option_id)
             SELECT $1, $2, unnest($3::bigint[])",
            task,
            field,
            options,
        )?,
        Some(value) => {
            let (mut text, mut number, mut day, mut flag) = (None, None, None, None);
            match value {
                Value::Text(value) => text = Some(value.as_str()),
                Value::Number(value) => number = Some(*value),
                Value::Date(value) => day = Some(value.to_string()),
                Value::Flag(value) => flag = Some(*value),
                Value::Options(_) => {}
            }
            run!(
                &mut *tx,
                "INSERT INTO field_values
                     (task_id, field_id, text_value, number_value, date_value, flag_value)
                 VALUES ($1, $2, $3, $4, $5::date, $6)",
                task,
                field,
                text,
                number,
                day,
                flag,
            )?;
        }
    }
    tx.commit().await
}
