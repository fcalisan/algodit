//! Kasanın tabloları. Burada hiçbir şey açılmaz: gelen de giden de kapalıdır.

use sqlx::{FromRow, PgExecutor, PgPool};

use super::{Error, run};
use crate::vault::{Cost, Lock, Locks};

const PASSWORD: &str = "password";
const RECOVERY: &str = "recovery";

#[derive(Clone, Debug)]
pub enum VaultEdit {
    /// Kasayı kurar. Kurulu kasanın üstüne yazmaz, hata verir.
    Create(Locks),
    SetPassword(Lock),
    SetRecovery(Lock),
    /// Kayıt yeniyse ekler, değilse yerine yazar.
    Save {
        id: i64,
        sealed: Vec<u8>,
    },
    Delete(i64),
    /// Kilitleri ve bütün kayıtları siler; kasa kurulmamış olur.
    Reset,
}

/// Kapalı bir kayıt: numarası ve şifreli hâli.
pub type SealedRecord = (i64, Vec<u8>);

#[derive(FromRow)]
struct Row {
    kind: String,
    salt: Vec<u8>,
    memory_kib: i32,
    passes: i32,
    sealed_key: Vec<u8>,
}

/// Kasa kurulmadıysa boştur.
pub async fn locks(pool: &PgPool) -> Result<Option<Locks>, Error> {
    let rows: Vec<Row> =
        sqlx::query_as("SELECT kind, salt, memory_kib, passes, sealed_key FROM vault_keys")
            .fetch_all(pool)
            .await?;
    let lock = |kind| {
        let row = rows.iter().find(|row| row.kind == kind)?;
        Some(Lock {
            salt: row.salt.clone(),
            cost: Cost {
                memory_kib: row.memory_kib.unsigned_abs(),
                passes: row.passes.unsigned_abs(),
            },
            sealed_key: row.sealed_key.clone(),
        })
    };
    let both = lock(PASSWORD).zip(lock(RECOVERY));
    Ok(both.map(|(password, recovery)| Locks { password, recovery }))
}

/// Bütün kayıtlar. Kasa açılırken bir kez okunur.
pub(super) async fn records(pool: &PgPool) -> Result<Vec<SealedRecord>, Error> {
    sqlx::query_as("SELECT id, sealed FROM vault_items")
        .fetch_all(pool)
        .await
}

impl VaultEdit {
    pub(super) async fn apply(&self, pool: &PgPool) -> Result<(), Error> {
        match self {
            Self::Create(locks) => {
                let mut tx = pool.begin().await?;
                insert(&mut *tx, PASSWORD, &locks.password).await?;
                insert(&mut *tx, RECOVERY, &locks.recovery).await?;
                tx.commit().await
            }
            Self::SetPassword(lock) => replace(pool, PASSWORD, lock).await,
            Self::SetRecovery(lock) => replace(pool, RECOVERY, lock).await,
            Self::Save { id, sealed } => run!(
                pool,
                "INSERT INTO vault_items (id, sealed) VALUES ($1, $2)
                 ON CONFLICT (id) DO UPDATE SET sealed = excluded.sealed",
                id,
                sealed,
            ),
            Self::Delete(id) => run!(pool, "DELETE FROM vault_items WHERE id = $1", id),
            Self::Reset => {
                // Birlikte silinir: kilidi olmayan kayıt bir daha açılamaz.
                let mut tx = pool.begin().await?;
                run!(&mut *tx, "DELETE FROM vault_items")?;
                run!(&mut *tx, "DELETE FROM vault_keys")?;
                tx.commit().await
            }
        }
    }
}

async fn insert(db: impl PgExecutor<'_>, kind: &str, lock: &Lock) -> Result<(), Error> {
    run!(
        db,
        "INSERT INTO vault_keys (kind, salt, memory_kib, passes, sealed_key)
         VALUES ($1, $2, $3, $4, $5)",
        kind,
        &lock.salt,
        count(lock.cost.memory_kib),
        count(lock.cost.passes),
        &lock.sealed_key,
    )
}

async fn replace(pool: &PgPool, kind: &str, lock: &Lock) -> Result<(), Error> {
    let done = sqlx::query(
        "UPDATE vault_keys SET salt = $2, memory_kib = $3, passes = $4, sealed_key = $5
         WHERE kind = $1",
    )
    .bind(kind)
    .bind(&lock.salt)
    .bind(count(lock.cost.memory_kib))
    .bind(count(lock.cost.passes))
    .bind(&lock.sealed_key)
    .execute(pool)
    .await?;
    // Değişecek satır yoksa yeni parola ya da kod hiçbir yere yazılmamıştır.
    if done.rows_affected() == 0 {
        return Err(Error::RowNotFound);
    }
    Ok(())
}

fn count(number: u32) -> i32 {
    i32::try_from(number).unwrap_or(i32::MAX)
}
