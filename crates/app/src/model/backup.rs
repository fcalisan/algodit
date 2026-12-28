//! Yedek düğmesinin durumu.

use std::path::PathBuf;

use algodit_core::backup;
use gpui_kit::{AppContext as _, Context};
use smol::channel::unbounded;

use super::{Job, Model};

pub enum Backup {
    Running,
    Taken(PathBuf),
    Failed(String),
}

impl Model {
    /// Bekleyen her şey yazıldıktan sonra yedek alır. Yedek kayıt sırasını
    /// tutmaz: o sırada çıkılırsa yazılanlar kaybolmasın.
    pub fn take_backup(&mut self, cx: &mut Context<Self>) {
        let Some(pool) = self.pool.clone() else {
            return;
        };
        if matches!(self.backup, Some(Backup::Running)) {
            return;
        }
        self.backup = Some(Backup::Running);
        self.flush_typed();
        let (done, flushed) = unbounded();
        self.send(Job::Flush(done));
        let taking = cx.background_spawn(async move {
            flushed.recv().await.ok();
            backup::take(&pool).await
        });
        cx.spawn(async move |this, cx| {
            let result = taking.await;
            this.update(cx, |this, cx| {
                this.backup = Some(match result {
                    Ok(folder) => Backup::Taken(folder),
                    Err(error) => Backup::Failed(error.to_string()),
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}
