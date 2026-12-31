//! Translations. To add a language, add a variant and its texts.

#[derive(Debug, Clone, Copy, Default)]
pub enum Lang {
    #[default]
    En,
    Ar,
    Zh,
}

pub fn powered_by(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Powered by Aetherion Engine",
        Lang::Ar => "مدعوم بمحرك Aetherion Engine",
        Lang::Zh => "由 Aetherion Engine 驱动",
    }
}
