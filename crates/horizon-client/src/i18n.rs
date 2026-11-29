//! Chinese for the launcher's own interface text.
//!
//! The launcher draws every label through [`Ui::text`](crate::ui_theme::Ui) and
//! passes the English string the code carries. [`t`] looks that string up in
//! the bundled table (`assets/lang/zh_cn.json`: English as key, `{}` marking a
//! value the page fills in) and returns the Chinese, or the English itself
//! where the table has no entry — player names, world names and server text
//! therefore pass through untouched.
use std::{collections::HashMap, sync::OnceLock};

/// The bundled table: `assets/lang/zh_cn.json`.
const ZH: &str = include_str!("../assets/lang/zh_cn.json");

/// One entry: the literal parts with `{}` holes between them, and its Chinese.
struct Entry {
    segments: Vec<String>,
    zh: String,
}

impl Entry {
    fn fill(&self, text: &str) -> Option<String> {
        let first = self.segments.first()?;
        let rest = text.strip_prefix(first.as_str())?;
        if self.segments.len() == 1 {
            return rest.is_empty().then(|| self.zh.clone());
        }
        let last = self.segments.last()?;
        let body = rest.strip_suffix(last.as_str())?;
        let mut values = Vec::with_capacity(self.segments.len().saturating_sub(1));
        let mut at = 0;
        for (i, segment) in self.segments.iter().enumerate().skip(1) {
            if i == self.segments.len() - 1 {
                values.push(&body[at..]);
                break;
            }
            let found = body[at..].find(segment.as_str())?;
            values.push(&body[at..at + found]);
            at += found + segment.len();
        }
        let mut out = String::with_capacity(self.zh.len() + text.len());
        let mut pieces = self.zh.split("{}");
        out.push_str(pieces.next().unwrap_or_default());
        for (value, piece) in values.into_iter().zip(pieces) {
            out.push_str(value);
            out.push_str(piece);
        }
        Some(out)
    }
}

struct Table {
    exact: HashMap<String, String>,
    patterns: Vec<Entry>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let raw: HashMap<String, String> = serde_json::from_str(ZH).unwrap_or_default();
        let mut exact = HashMap::with_capacity(raw.len());
        let mut patterns = Vec::new();
        for (key, zh) in raw {
            if key.contains("{}") {
                let segments: Vec<String> = key.split("{}").map(str::to_owned).collect();
                patterns.push(Entry { segments, zh });
            } else {
                exact.insert(key, zh);
            }
        }
        patterns.sort_by_key(|e| {
            std::cmp::Reverse(e.segments.iter().map(String::len).sum::<usize>())
        });
        Table { exact, patterns }
    })
}

/// Whether the player turned the Chinese off (`STARLING_LANG=en`).
fn disabled() -> bool {
    static DISABLED: OnceLock<bool> = OnceLock::new();
    *DISABLED.get_or_init(|| {
        std::env::var("STARLING_LANG")
            .is_ok_and(|v| !v.to_ascii_lowercase().starts_with("zh"))
    })
}

/// `text` in Chinese, or `text` itself where the table has no entry.
pub fn t(text: &str) -> String {
    if disabled() {
        return text.to_owned();
    }
    let table = table();
    if let Some(zh) = table.exact.get(text) {
        return zh.clone();
    }
    for entry in &table.patterns {
        if let Some(zh) = entry.fill(text) {
            return zh;
        }
    }
    text.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_entry_fills_its_holes() {
        let entry = Entry {
            segments: vec!["Starting ".into(), "…".into()],
            zh: "正在启动 {}…".into(),
        };
        assert_eq!(
            entry.fill("Starting Starling…").as_deref(),
            Some("正在启动 Starling…")
        );
        assert_eq!(entry.fill("Starting Starling"), None);
    }

    #[test]
    fn the_table_parses() {
        assert!(!table().exact.is_empty());
    }
}
