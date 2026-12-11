//! Domain types shared by the static generator and the browser.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Locale {
    En,
    Id,
}
impl Locale {
    pub const ALL: [Self; 2] = [Self::En, Self::Id];
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Id => "id",
        }
    }
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::En => "",
            Self::Id => "/id",
        }
    }
    pub const fn alternate(self) -> Self {
        match self {
            Self::En => Self::Id,
            Self::Id => Self::En,
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "en" => Some(Self::En),
            "id" => Some(Self::Id),
            _ => None,
        }
    }
    pub const fn is_id(self) -> bool {
        matches!(self, Self::Id)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Theme {
    Light,
    Dark,
}
impl Theme {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
    pub const fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Category {
    Autonomy,
    Software,
    Embedded,
}
impl Category {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "autonomy" => Some(Self::Autonomy),
            "software" => Some(Self::Software),
            "embedded" => Some(Self::Embedded),
            _ => None,
        }
    }
    pub const fn key(self) -> &'static str {
        match self {
            Self::Autonomy => "autonomy",
            Self::Software => "software",
            Self::Embedded => "embedded",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Filter {
    All,
    Category(Category),
}
impl Filter {
    pub fn parse(s: &str) -> Option<Self> {
        if s == "all" {
            Some(Self::All)
        } else {
            Category::parse(s).map(Self::Category)
        }
    }
    pub fn accepts(self, category: Category) -> bool {
        match self {
            Self::All => true,
            Self::Category(c) => c == category,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn locale_round_trip() {
        for l in Locale::ALL {
            assert_eq!(Locale::parse(l.code()), Some(l));
            assert_eq!(l.alternate().alternate(), l);
        }
        assert_eq!(Locale::parse("unknown"), None);
    }
    #[test]
    fn theme_round_trip() {
        for t in [Theme::Light, Theme::Dark] {
            assert_eq!(Theme::parse(t.as_str()), Some(t));
            assert_eq!(t.toggle().toggle(), t);
        }
        assert_eq!(Theme::parse("system"), None);
    }
    #[test]
    fn filters_are_exhaustive() {
        for c in [Category::Autonomy, Category::Software, Category::Embedded] {
            assert_eq!(Category::parse(c.key()), Some(c));
            for other in [Category::Autonomy, Category::Software, Category::Embedded] {
                assert_eq!(Filter::Category(c).accepts(other), c == other);
                assert!(Filter::All.accepts(other));
            }
        }
        assert_eq!(Filter::parse("invalid"), None);
    }
}
