use anyhow::{Context, Result};
use icu_locale_core::Locale;

/// A language the pages speak: Brina speaks English alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
}

/// A text the pages show.
pub type Text = &'static str;

impl Lang {
    /// The languages, in the order the language page lists them.
    pub const ALL: [Lang; 1] = [Lang::En];

    /// The language's name, written in it.
    pub fn name(self) -> &'static str {
        "English"
    }

    /// The language as a locale, which [`Lang::for_locale`] reads back.
    pub fn tag(self) -> &'static str {
        "en"
    }

    /// The text in this language.
    pub fn pick<T>(self, text: T) -> T {
        text
    }

    /// The language for a locale: English, whatever the system names, once
    /// the locale reads as one.
    pub fn for_locale(tag: &str) -> Result<Lang> {
        // ICU takes a hyphen alone between the parts of a locale.
        Locale::try_from_str(&tag.replace('_', "-")).with_context(|| format!("read the locale {tag:?}"))?;
        Ok(Lang::En)
    }
}

/// A text made as [`format!`] makes it of the values it names:
/// `tr!(l, "Couldn't mount {base}")`.
#[macro_export]
macro_rules! tr {
    ($l:expr, $en:literal $(,)?) => {{
        let _ = $l;
        format!($en)
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    use proc_macro2::{TokenStream, TokenTree};
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;
    use syn::visit::Visit;

    /// The texts a source file writes: its string literals, those among a
    /// macro's arguments too.
    #[derive(Default)]
    struct Texts(Vec<String>);

    impl Texts {
        fn tokens(&mut self, tokens: TokenStream) {
            for tree in tokens {
                match tree {
                    TokenTree::Literal(lit) => {
                        if let syn::Lit::Str(s) = syn::Lit::new(lit) {
                            self.0.push(s.value());
                        }
                    }
                    TokenTree::Group(group) => self.tokens(group.stream()),
                    TokenTree::Ident(_) | TokenTree::Punct(_) => {}
                }
            }
        }
    }

    impl<'ast> Visit<'ast> for Texts {
        fn visit_lit_str(&mut self, lit: &'ast syn::LitStr) {
            self.0.push(lit.value());
        }

        fn visit_macro(&mut self, mac: &'ast syn::Macro) {
            self.tokens(mac.tokens.clone());
        }
    }

    /// Read into `texts` what every source file in `folder` writes, those
    /// in the folders under it too.
    fn read(texts: &mut Texts, folder: &Path) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                read(texts, &path);
                continue;
            }
            let file = syn::parse_file(&fs::read_to_string(&path).unwrap()).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()));
            texts.visit_file(&file);
        }
    }

    #[test]
    fn the_typeface_draws_every_text_the_pages_write() {
        let f = crate::font::bundled();
        let mut texts = Texts::default();
        read(&mut texts, &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
        assert!(texts.0.iter().any(|t| t.contains("Signature")), "the texts are read");
        let missing: BTreeSet<char> = texts.0.iter().flat_map(|t| t.chars()).filter(|&ch| !ch.is_control() && !f.body.has(ch)).collect();
        assert!(missing.is_empty(), "the typeface draws none of {missing:?}");
    }

    #[test]
    fn the_pages_write_no_chinese() {
        let mut texts = Texts::default();
        read(&mut texts, &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
        let cjk = |ch: char| matches!(ch, '\u{2e80}'..='\u{2fdf}' | '\u{3000}'..='\u{303f}' | '\u{3400}'..='\u{9fff}' | '\u{ff00}'..='\u{ffef}');
        let chinese: Vec<&String> = texts.0.iter().filter(|t| t.chars().any(cjk)).collect();
        assert!(chinese.is_empty(), "texts in Chinese: {chinese:?}");
    }

    #[test]
    fn every_locale_is_english() {
        let of = |tag| Lang::for_locale(tag).unwrap();
        for tag in ["zh-CN", "zh_CN", "zh-TW", "en-US", "en-IN", "ja-JP"] {
            assert_eq!(of(tag), Lang::En, "{tag}");
        }
        assert!(Lang::for_locale("not a locale").is_err());
        assert_eq!(of(Lang::En.tag()), Lang::En);
    }

    #[test]
    fn a_text_is_made_of_the_values_it_names() {
        assert_eq!(Lang::En.pick("Settings"), "Settings");
        let base = "vendor";
        assert_eq!(tr!(Lang::En, "Couldn't mount {base}"), "Couldn't mount vendor");
        assert_eq!(Lang::ALL.map(Lang::name), ["English"]);
    }
}
