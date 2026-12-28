//! Kasadaki kayıtlar. Kasa açıkken doğru olan bellektekidir: yazılan hemen
//! şifrelenir ve sıraya yalnızca şifreli hâli girer.

use algodit_core::{
    db::{
        board::Edit,
        vault::{SealedRecord, VaultEdit},
    },
    vault::{Record, Template, VaultKey, new_id},
};
use gpui_kit::Context;

use super::Model;

pub struct OpenVault {
    key: VaultKey,
    /// Ada göre sıralıdır.
    records: Vec<(i64, Record)>,
    /// Açılamayan kayıtların sayısı. Veritabanında dururlar.
    unreadable: usize,
    /// Eklenen ama henüz hiçbir şey yazılmayan kayıt.
    draft: Option<i64>,
}

impl OpenVault {
    pub(super) fn new(key: VaultKey, sealed: Vec<SealedRecord>) -> Self {
        let all = sealed.len();
        let open = |(id, sealed): SealedRecord| Some((id, Record::open(&key, id, &sealed)?));
        let records: Vec<_> = sealed.into_iter().filter_map(open).collect();
        let mut vault = Self {
            unreadable: all - records.len(),
            key,
            records,
            draft: None,
        };
        vault.sort();
        vault
    }

    fn sort(&mut self) {
        self.records
            .sort_by_cached_key(|(id, record)| (record.order(), *id));
    }
}

impl Model {
    /// Kasa kilitliyse boştur.
    pub fn records(&self) -> &[(i64, Record)] {
        self.vault.open.as_ref().map_or(&[], |open| &open.records)
    }

    pub fn record(&self, id: i64) -> Option<&Record> {
        let mut all = self.records().iter();
        all.find(|(other, _)| *other == id)
            .map(|(_, record)| record)
    }

    pub fn unreadable_records(&self) -> usize {
        self.vault.open.as_ref().map_or(0, |open| open.unreadable)
    }

    /// Kaydı bellekte açar ve numarasını verir. İlk yazılana kadar saklanmaz.
    pub fn new_record(&mut self, template: Template) -> Option<i64> {
        self.drop_draft();
        let open = self.vault.open.as_mut()?;
        let id = new_id();
        open.records.push((id, Record::new(template)));
        open.draft = Some(id);
        open.sort();
        Some(id)
    }

    /// Hiçbir şey yazılmayan yeni kaydı unutur.
    pub fn drop_draft(&mut self) {
        if let Some(open) = &mut self.vault.open
            && let Some(draft) = open.draft.take()
        {
            open.records.retain(|(id, _)| *id != draft);
        }
    }

    /// Kaydı değiştirir ve yazma durunca kaydeder. Kayıt silindiyse, kasa
    /// kilitlendiyse ya da hiçbir şey değişmediyse bir şey yapmaz.
    pub fn change_record(
        &mut self,
        id: i64,
        change: impl FnOnce(&mut Record),
        cx: &mut Context<Self>,
    ) {
        let Some(open) = &mut self.vault.open else {
            return;
        };
        let Some((_, record)) = open.records.iter_mut().find(|(other, _)| *other == id) else {
            return;
        };
        let before = record.clone();
        change(record);
        if *record == before {
            return;
        }
        let sealed = record.seal(&open.key, id);
        if record.title != before.title {
            open.sort();
        }
        open.draft = open.draft.filter(|draft| *draft != id);
        self.vault.note = None;
        let edit = Edit::Vault(VaultEdit::Save { id, sealed });
        self.edit_typed(("kasa", id, 0), edit, cx);
        cx.notify();
    }

    pub fn delete_record(&mut self, id: i64) {
        let Some(open) = &mut self.vault.open else {
            return;
        };
        open.records.retain(|(other, _)| *other != id);
        self.vault.note = None;
        // `edit` önce bekleyen yazıyı yollar; sonra gitseydi kaydı geri getirirdi.
        self.edit(Edit::Vault(VaultEdit::Delete(id)));
    }

    pub(super) fn on_vault_read(&mut self, read: Result<Vec<SealedRecord>, String>) {
        // Okunurken kilitlendiyse anahtar yoktur, gelen atılır.
        let Some(key) = self.vault.opening.take() else {
            return;
        };
        match read {
            Ok(sealed) => self.vault.open = Some(OpenVault::new(key, sealed)),
            Err(error) => {
                let problem = format!("Kayıtlar okunamadı: {error}");
                self.vault.note = Some((problem.into(), true));
            }
        }
    }
}
