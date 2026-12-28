//! Editör penceresinin başlığından proje ve dil.
//!
//! Dosya adı hiçbir zaman proje diye dönmez: hangi parçanın proje olduğu
//! anlaşılmıyorsa proje boş kalır.

use std::collections::HashSet;

use crate::activity::Detail;

const EDITORS: [&str; 16] = [
    "com.apple.dt.Xcode",
    "com.exafunction.windsurf",
    "com.google.android.studio",
    "com.google.antigravity",
    "com.google.antigravity-ide",
    "com.microsoft.VSCode",
    "com.microsoft.VSCodeInsiders",
    "com.panic.Nova",
    "com.sublimetext.3",
    "com.sublimetext.4",
    // Cursor
    "com.todesktop.230313mzl4w4u92",
    "com.trae.app",
    "com.vscodium",
    "dev.zed.Zed",
    "dev.zed.Zed-Preview",
    "org.vim.MacVim",
];

/// Başlığı `proje — sekme` olan editör. 28 Aralık 2026'da bu bilgisayarda
/// ölçüldü. Sekme dosya olmayabilir, o zaman uzantıya bakılamaz.
const PROJECT_FIRST: &str = "com.google.antigravity-ide";

/// Başlığında proje ve dosya yazan bir program mı?
pub fn is_editor(bundle_id: &str) -> bool {
    EDITORS.contains(&bundle_id) || bundle_id.starts_with("com.jetbrains.")
}

/// `main.rs — algodit` ya da `algodit — main.rs`. `app` programın adı,
/// `known` daha önce okunan projelerdir.
pub fn read(title: &str, bundle_id: &str, app: &str, known: &HashSet<String>) -> Detail {
    let parts: Vec<&str> = title
        .split(" — ")
        .flat_map(|part| part.split(" – "))
        // Kaydedilmemiş dosyanın işareti.
        .map(|part| part.trim_matches(|c: char| c.is_whitespace() || "●•*".contains(c)))
        .filter(|part| !part.is_empty() && *part != app)
        .filter(|part| !matches!(*part, "Edited" | "Düzenlendi"))
        .collect();
    let files: Vec<(usize, &str)> = parts
        .iter()
        .enumerate()
        .filter_map(|(ix, part)| Some((ix, language(part)?)))
        .collect();
    let by_place = match files[..] {
        [(0, _)] => parts.get(1),
        [(1, _)] if parts.len() == 2 => parts.first(),
        [(0, _), ..] => None,
        _ if bundle_id == PROJECT_FIRST && parts.len() > 1 => parts.first(),
        // Adında ` — ` geçen bir dosya olabilir.
        _ => None,
    };
    let project = parts
        .iter()
        .find(|part| known.contains(folder(part)))
        .or(by_place)
        .map(|part| folder(part))
        .filter(|name| !name.is_empty());
    Detail {
        project: project.map(String::from),
        language: match files[..] {
            [(_, language)] => Some(language.into()),
            _ => None,
        },
        site: None,
    }
}

/// `algodit [~/Projects/algodit]` ve `~/Projects/algodit` için de `algodit`.
fn folder(part: &str) -> &str {
    let part = part.split(" [").next().unwrap_or(part).trim();
    part.rsplit('/').next().unwrap_or(part)
}

/// Dosya adının dili. Tanınmayan uzantı dosya sayılmaz.
fn language(part: &str) -> Option<&'static str> {
    // `main.rs (Working Tree)` ve `src/main.rs [core]`.
    let name = part.split(" (").next()?.split(" [").next()?;
    let name = name.rsplit('/').next()?;
    match name {
        "Dockerfile" => return Some("Docker"),
        "Makefile" => return Some("Make"),
        "CMakeLists.txt" => return Some("CMake"),
        _ => {}
    }
    let (_, extension) = name.rsplit_once('.')?;
    Some(match extension.to_ascii_lowercase().as_str() {
        "astro" => "Astro",
        "c" | "h" => "C",
        "cc" | "cpp" | "cxx" | "hpp" => "C++",
        "cs" => "C#",
        "css" => "CSS",
        "csv" => "CSV",
        "dart" => "Dart",
        "ex" | "exs" => "Elixir",
        "go" => "Go",
        "gradle" | "groovy" => "Groovy",
        "graphql" | "gql" => "GraphQL",
        "html" | "htm" => "HTML",
        "ipynb" => "Jupyter",
        "java" => "Java",
        "js" | "cjs" | "mjs" | "jsx" => "JavaScript",
        "json" | "jsonc" | "jsonl" => "JSON",
        "kt" | "kts" => "Kotlin",
        "lua" => "Lua",
        "m" | "mm" => "Objective-C",
        "md" | "mdx" | "markdown" => "Markdown",
        "php" => "PHP",
        "prisma" => "Prisma",
        "proto" => "Protobuf",
        "py" | "pyi" => "Python",
        "r" => "R",
        "rb" => "Ruby",
        "rs" => "Rust",
        "scala" => "Scala",
        "scss" | "sass" | "less" => "SCSS",
        "sh" | "bash" | "zsh" => "Shell",
        "sql" => "SQL",
        "svelte" => "Svelte",
        "svg" => "SVG",
        "swift" => "Swift",
        "tf" => "Terraform",
        "toml" => "TOML",
        "ts" | "cts" | "mts" | "tsx" => "TypeScript",
        "txt" => "Düz metin",
        "vue" => "Vue",
        "xml" | "plist" => "XML",
        "yaml" | "yml" => "YAML",
        "zig" => "Zig",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_with(title: &str, known: &[&str]) -> (Option<String>, Option<String>) {
        let known = known.iter().map(|name| name.to_string()).collect();
        let detail = read(title, "com.microsoft.VSCode", "Code", &known);
        (detail.project, detail.language)
    }

    fn check(title: &str, project: Option<&str>, language: Option<&str>) {
        let expected = (project.map(String::from), language.map(String::from));
        assert_eq!(read_with(title, &[]), expected, "{title}");
    }

    #[test]
    fn proje_ve_dil_iki_sirada_da_bulunur() {
        check("main.rs — algodit", Some("algodit"), Some("Rust"));
        check("algodit — main.rs", Some("algodit"), Some("Rust"));
        check(
            "algodit – src/App.TSX [web]",
            Some("algodit"),
            Some("TypeScript"),
        );
        check("● README.md — algodit", Some("algodit"), Some("Markdown"));
        check(
            "main.rs (Working Tree) — algodit — İş",
            Some("algodit"),
            Some("Rust"),
        );
        check(
            "main.rs — algodit [SSH: sunucu]",
            Some("algodit"),
            Some("Rust"),
        );
        check("Dockerfile — algodit", Some("algodit"), Some("Docker"));
        check(
            "algodit [~/Projects/algodit] – main.rs",
            Some("algodit"),
            Some("Rust"),
        );
    }

    #[test]
    fn dosya_adi_proje_sanilmaz() {
        // Uzantısız ya da kaydedilmemiş dosya, klasörsüz pencere.
        for title in ["LICENSE — algodit", "● Untitled-1 — algodit", "algodit", ""] {
            check(title, None, None);
        }
        check("main.rs", None, Some("Rust"));
        check("main.rs — Code", None, Some("Rust"));
        check("main.swift — Edited", None, Some("Swift"));
        // Dosyanın adı `not — eski.md`.
        check("not — eski.md — algodit", None, Some("Markdown"));
        // Projenin adı da dosyaya benziyor.
        check("index.ts — next.js", None, None);
    }

    #[test]
    fn bilinen_proje_dosyasiz_da_bulunur() {
        let algodit = Some("algodit".to_string());
        for title in ["algodit", "LICENSE — algodit", "algodit — Untitled-1"] {
            assert_eq!(read_with(title, &["algodit"]), (algodit.clone(), None));
        }
        assert_eq!(
            read_with("not — eski.md — algodit", &["algodit"]),
            (algodit, Some("Markdown".into()))
        );
        assert_eq!(read_with("LICENSE — başka", &["algodit"]), (None, None));
    }

    #[test]
    fn sirasi_bilinen_editorde_sekme_dosya_olmayabilir() {
        let check = |title: &str, project: Option<&str>, language: Option<&str>| {
            let detail = read(title, PROJECT_FIRST, "Antigravity IDE", &HashSet::new());
            assert_eq!(detail.project.as_deref(), project, "{title}");
            assert_eq!(detail.language.as_deref(), language, "{title}");
        };
        check("algodit — Sohbet", Some("algodit"), None);
        check("algodit — LICENSE", Some("algodit"), None);
        check("algodit — not — eski.md", Some("algodit"), Some("Markdown"));
        // Klasör açık değilken tek parça kalır.
        check("LICENSE", None, None);
        check("LICENSE — Antigravity IDE", None, None);
        // Sıra ayarlardan değiştirilmişse uzantı yine ayırır.
        check("main.rs — algodit — İş", Some("algodit"), Some("Rust"));
        check("a.rs — b.rs — algodit", None, None);
    }

    #[test]
    fn editorler_taninir() {
        assert!(is_editor("com.google.antigravity-ide"));
        assert!(is_editor("com.jetbrains.rustrover"));
        assert!(!is_editor("com.apple.Safari"));
    }
}
