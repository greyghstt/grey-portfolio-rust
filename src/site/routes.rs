use crate::model::{Category, Locale};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Project {
    PredictiveMaintenance,
    Ratze,
    Environmental,
    SensorHealth,
    Portfolio,
}
impl Project {
    pub const ALL: [Self; 5] = [
        Self::PredictiveMaintenance,
        Self::Ratze,
        Self::Environmental,
        Self::SensorHealth,
        Self::Portfolio,
    ];
    pub const fn slug(self) -> &'static str {
        match self {
            Self::PredictiveMaintenance => "predictive-maintenance",
            Self::Ratze => "ratze-robotics",
            Self::Environmental => "environmental-monitoring",
            Self::SensorHealth => "sensor-health",
            Self::Portfolio => "personal-portfolio",
        }
    }
    pub const fn category(self) -> Category {
        match self {
            Self::PredictiveMaintenance | Self::Portfolio => Category::Software,
            Self::Ratze => Category::Autonomy,
            Self::Environmental | Self::SensorHealth => Category::Embedded,
        }
    }
    pub const fn number(self) -> &'static str {
        match self {
            Self::PredictiveMaintenance => "01",
            Self::Ratze => "02",
            Self::Environmental => "03",
            Self::SensorHealth => "04",
            Self::Portfolio => "05",
        }
    }
    pub const fn next(self) -> Self {
        match self {
            Self::PredictiveMaintenance => Self::Ratze,
            Self::Ratze => Self::Environmental,
            Self::Environmental => Self::SensorHealth,
            Self::SensorHealth => Self::Portfolio,
            Self::Portfolio => Self::PredictiveMaintenance,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Page {
    Home,
    About,
    Work,
    Contact,
    Project(Project),
    Missing,
}
impl Page {
    pub fn path(self) -> String {
        match self {
            Self::Home => "/".into(),
            Self::About => "/about/".into(),
            Self::Work => "/work/".into(),
            Self::Contact => "/contact/".into(),
            Self::Project(p) => format!("/work/{}/", p.slug()),
            Self::Missing => "/404.html".into(),
        }
    }
    pub const fn section(self) -> Self {
        match self {
            Self::Project(_) => Self::Work,
            p => p,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Route {
    pub locale: Locale,
    pub page: Page,
}
impl Route {
    pub fn path(self) -> String {
        format!("{}{}", self.locale.prefix(), self.page.path())
    }
    pub fn alternate(self) -> String {
        Self {
            locale: self.locale.alternate(),
            page: if self.page == Page::Missing {
                Page::Home
            } else {
                self.page
            },
        }
        .path()
    }
    pub fn all() -> impl Iterator<Item = Self> {
        Locale::ALL.into_iter().flat_map(|locale| {
            [Page::Home, Page::About, Page::Work, Page::Contact]
                .into_iter()
                .chain(Project::ALL.map(Page::Project))
                .map(move |page| Self { locale, page })
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unique_routes() {
        let paths: std::collections::BTreeSet<_> = Route::all().map(Route::path).collect();
        assert_eq!(paths.len(), 18);
        for r in Route::all() {
            assert!(paths.contains(&r.alternate()));
        }
    }
    #[test]
    fn project_cycle() {
        let mut p = Project::PredictiveMaintenance;
        let mut seen = Vec::new();
        for _ in Project::ALL {
            assert!(!seen.contains(&p));
            seen.push(p);
            p = p.next();
        }
        assert_eq!(p, Project::PredictiveMaintenance);
    }
}
