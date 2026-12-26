//! The language the plugin's messages are written in.
//!
//! A message belongs to the interface around it: someone who reads Spanish text in an English
//! browser sees an English title and English buttons, so the sentence between them should be
//! English too. The plugin keeps every message in Spanish and English. Until the host says which
//! language its interface uses, the messages follow the text and stay Spanish.

/// The language of the messages the rules write.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageLanguage {
    /// The language of the text, used when the host does not name one.
    #[default]
    Spanish,
    English,
}

impl MessageLanguage {
    /// The message language for an interface language given as a BCP 47 tag (`es`, `es-MX`,
    /// `en-GB`, `de`). Spanish for a Spanish interface; English for any other, because English is
    /// what the rest of a non-Spanish interface around the message is in. `None` for an empty or
    /// malformed tag, which leaves the messages as they are.
    pub fn for_interface(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_']).next()?.trim();
        if primary.is_empty() || !primary.chars().all(|c| c.is_ascii_alphabetic()) {
            return None;
        }
        Some(if primary.eq_ignore_ascii_case("es") {
            Self::Spanish
        } else {
            Self::English
        })
    }

    /// `spanish` or `english`, whichever is in this language.
    pub fn pick<'a>(self, spanish: &'a str, english: &'a str) -> &'a str {
        match self {
            Self::Spanish => spanish,
            Self::English => english,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MessageLanguage;

    #[test]
    fn a_spanish_interface_gets_spanish_messages() {
        for tag in ["es", "es-MX", "ES", "es_ES"] {
            assert_eq!(
                MessageLanguage::for_interface(tag),
                Some(MessageLanguage::Spanish),
                "{tag}"
            );
        }
    }

    #[test]
    fn any_other_interface_gets_english_messages() {
        for tag in ["en", "en-GB", "en_UK", "de-DE", "cs"] {
            assert_eq!(
                MessageLanguage::for_interface(tag),
                Some(MessageLanguage::English),
                "{tag}"
            );
        }
    }

    #[test]
    fn a_tag_that_is_not_one_changes_nothing() {
        for tag in ["", "-", "1x", " "] {
            assert_eq!(MessageLanguage::for_interface(tag), None, "{tag:?}");
        }
    }

    #[test]
    fn without_a_tag_the_messages_are_spanish() {
        assert_eq!(MessageLanguage::default(), MessageLanguage::Spanish);
    }
}
