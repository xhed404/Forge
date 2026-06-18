use forge_core::Language;
use std::path::Path;

pub fn detect_language(path: &Path, content: &[u8]) -> Language {
    if let Some(language) = by_extension(path) {
        return language;
    }
    if let Some(language) = by_shebang(content) {
        return language;
    }
    Language::Unknown
}

fn by_extension(path: &Path) -> Option<Language> {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
    {
        "rs" => Some(Language::Rust),
        "c" | "h" => Some(Language::C),
        "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => Some(Language::Cpp),
        "java" => Some(Language::Java),
        "py" => Some(Language::Python),
        "ts" | "tsx" => Some(Language::TypeScript),
        "js" | "jsx" | "mjs" | "cjs" => Some(Language::JavaScript),
        "go" => Some(Language::Go),
        "clj" | "cljs" | "cljc" | "edn" => Some(Language::Clojure),
        _ => None,
    }
}

fn by_shebang(content: &[u8]) -> Option<Language> {
    let first = std::str::from_utf8(content).ok()?.lines().next()?;
    if first.starts_with("#!") && first.contains("python") {
        Some(Language::Python)
    } else {
        None
    }
}
