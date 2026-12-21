//! The language of text Demand writes outside its pages: emails, in the page language of the request that
//! sends them, and what players read on a bridge.

use crate::app::localized;

/// A language Demand writes in; anything else gets English.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    En,
    Ru,
}

impl Lang {
    /// The language of a volt locale code, such as `ctx.locale()`.
    pub fn from_locale(locale: &str) -> Self {
        if locale == "ru" { Self::Ru } else { Self::En }
    }

    /// The locale code, as stored and sent to agents.
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
        }
    }

    /// A page of the panel in this language, such as `/ru/verify-email`.
    pub fn page(self, path: &str) -> String {
        match self {
            Self::En => path.to_owned(),
            Self::Ru => localized("ru", path),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Lang;

    #[test]
    fn links_open_the_page_in_the_language_of_the_email() {
        assert_eq!(Lang::from_locale("ru").page("/invite"), "/ru/invite");
        assert_eq!(Lang::from_locale("en").page("/invite"), "/invite");
        assert_eq!(Lang::from_locale("de"), Lang::En);
    }
}
