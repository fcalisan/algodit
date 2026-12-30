//! Hızlı not: `⌃⌥F` ile yazılanın başlığı ve alındığı yer.

use std::collections::HashSet;

use crate::{day::lower, db::ideas::IdeaRow, editor_title};

/// Notun alındığı program, editördeyse proje klasörüyle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub bundle_id: String,
    pub app: String,
    pub folder: Option<String>,
}

impl Source {
    /// Pencere başlığından yalnızca editörün proje klasörü alınır. `known`
    /// daha önce okunan klasörlerdir.
    pub fn read(
        bundle_id: String,
        app: String,
        title: Option<&str>,
        known: &HashSet<String>,
    ) -> Self {
        let title = title.filter(|_| editor_title::is_editor(&bundle_id));
        let folder =
            title.and_then(|title| editor_title::read(title, &bundle_id, &app, known).project);
        Self {
            bundle_id,
            app,
            folder,
        }
    }

    pub fn label(&self) -> String {
        match &self.folder {
            Some(folder) => format!("{} · {folder}", self.app),
            None => self.app.clone(),
        }
    }
}

/// Birlikte görülen notların ortak yeri.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    App(String),
    /// Hangi editörde açıldığına bakılmaz.
    Folder(String),
}

impl Origin {
    /// Klasör biliniyorsa program önemsizdir.
    pub fn of(source: &Source) -> Self {
        match &source.folder {
            Some(folder) => Self::Folder(folder.clone()),
            None => Self::App(source.bundle_id.clone()),
        }
    }

    pub fn holds(&self, idea: &IdeaRow) -> bool {
        match self {
            Self::App(bundle_id) => idea.bundle_id.as_ref() == Some(bundle_id),
            Self::Folder(folder) => idea.folder.as_ref() == Some(folder),
        }
    }
}

/// Fikirlerin alındığı yerler ve adları: önce programlar, sonra klasörler,
/// ikisi de ada göre.
pub fn origins(ideas: &[IdeaRow]) -> Vec<(Origin, String)> {
    let mut apps: Vec<(Origin, String)> = Vec::new();
    let mut folders: Vec<(Origin, String)> = Vec::new();
    // Yeni fikir önde: programın adı değiştiyse yenisi yazılır.
    for source in ideas.iter().filter_map(IdeaRow::source) {
        let app = Origin::App(source.bundle_id);
        if !apps.iter().any(|(known, _)| *known == app) {
            apps.push((app, source.app));
        }
        if let Some(name) = source.folder {
            let folder = Origin::Folder(name.clone());
            if !folders.iter().any(|(known, _)| *known == folder) {
                folders.push((folder, format!("Klasör: {name}")));
            }
        }
    }
    apps.sort_by_key(|(_, name)| lower(name));
    folders.sort_by_key(|(_, name)| lower(name));
    apps.append(&mut folders);
    apps
}

/// İlk dolu satır başlık, gerisi nottur. Hiç yazı yoksa `None` döner.
pub fn split(text: &str) -> Option<(String, String)> {
    let text = text.trim();
    let (title, rest) = text.split_once('\n').unwrap_or((text, ""));
    let title = title.trim();
    (!title.is_empty()).then(|| (title.to_owned(), rest.trim_matches('\n').to_owned()))
}

/// Klasörle aynı adlı proje. Birden çoksa hangisi olduğu bilinemez.
pub fn project_named<'a>(
    folder: &str,
    projects: impl IntoIterator<Item = (i64, &'a str)>,
) -> Option<i64> {
    // `API` ile `api`, `IŞIK` ile `ışık` aynı addır.
    let key = |name: &str| lower(name.trim()).replace('ı', "i");
    let wanted = key(folder);
    let mut same = projects
        .into_iter()
        .filter(|(_, name)| key(name) == wanted)
        .map(|(id, _)| id);
    let project = same.next();
    project.filter(|_| same.next().is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: &str = "com.microsoft.VSCode";

    fn source(bundle_id: &str, app: &str, title: Option<&str>) -> Source {
        Source::read(bundle_id.into(), app.into(), title, &HashSet::new())
    }

    fn idea(id: i64, source: Option<Source>) -> IdeaRow {
        let (bundle_id, app_name, folder) = match source {
            Some(source) => (Some(source.bundle_id), Some(source.app), source.folder),
            None => (None, None, None),
        };
        IdeaRow {
            id,
            title: id.to_string(),
            has_notes: false,
            project_ids: Vec::new(),
            bundle_id,
            app_name,
            folder,
        }
    }

    #[test]
    fn klasor_yalnizca_editorun_basligindan_okunur() {
        let code = source(CODE, "Code", Some("main.rs — algodit"));
        assert_eq!(code.folder.as_deref(), Some("algodit"));
        assert_eq!(code.label(), "Code · algodit");
        let mail = source("com.apple.mail", "Mail", Some("gizli.txt — kutu"));
        assert_eq!(mail.folder, None);
        assert_eq!(mail.label(), "Mail");
        assert_eq!(source(CODE, "Code", None).label(), "Code");
    }

    #[test]
    fn klasorun_notlari_her_editorde_gorunur() {
        let title = Some("main.rs — algodit");
        let zed = source("dev.zed.Zed", "Zed", title);
        let ideas = [
            idea(4, Some(source(CODE, "Code", title))),
            idea(3, Some(source(CODE, "Code", None))),
            idea(2, Some(zed.clone())),
            idea(1, None),
        ];
        let ids = |origin: Origin| -> Vec<i64> {
            let held = ideas.iter().filter(|idea| origin.holds(idea));
            held.map(|idea| idea.id).collect()
        };
        assert_eq!(ids(Origin::of(&zed)), [4, 2]);
        assert_eq!(ids(Origin::of(&source(CODE, "Code", None))), [4, 3]);
        let names: Vec<_> = origins(&ideas).into_iter().map(|(_, name)| name).collect();
        assert_eq!(names, ["Code", "Zed", "Klasör: algodit"]);
        assert!(origins(&ideas[3..]).is_empty());
    }

    #[test]
    fn ilk_dolu_satir_basliktir() {
        let split = |text| split(text).map(|(title, rest)| format!("{title}|{rest}"));
        assert_eq!(split("Süt al").as_deref(), Some("Süt al|"));
        assert_eq!(
            split("\n  Alışveriş \n\n- süt\n  - yağsız\n\n").as_deref(),
            Some("Alışveriş|- süt\n  - yağsız")
        );
        assert_eq!(split(" \n \n"), None);
    }

    #[test]
    fn klasor_ayni_adli_tek_projeye_baglanir() {
        let projects = [(1, "Algodit"), (2, "IŞIK"), (3, "api"), (4, "API")];
        let find = |folder| project_named(folder, projects);
        assert_eq!(find("algodit"), Some(1));
        assert_eq!(find("ALGODIT"), Some(1));
        assert_eq!(find("ışık"), Some(2));
        assert_eq!(find("api"), None);
        assert_eq!(find("lostra"), None);
    }
}
