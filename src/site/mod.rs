//! Native-only static rendering. Templates are checked at compile time by Askama.
mod content;
mod metadata;
mod routes;
use crate::model::Locale;
use askama::Template;
use content::{Case, case};
use metadata::{Meta, metadata};
use routes::{Page, Project, Route};
use std::{error::Error, fs, io, path::Path};

pub const ORIGIN: &str = "https://portfolio.greyghst.my.id";
type BuildResult<T> = Result<T, Box<dyn Error>>;
struct NavItem {
    path: String,
    label: &'static str,
    active: bool,
}
struct Card {
    path: String,
    slug: &'static str,
    category: &'static str,
    number: &'static str,
    cover: &'static str,
    alt: &'static str,
    meta: &'static str,
    title: &'static str,
    summary: &'static str,
    status: &'static str,
}
impl Card {
    fn new(locale: Locale, p: Project) -> Self {
        let data = case(locale, p);
        Self {
            path: Route {
                locale,
                page: Page::Project(p),
            }
            .path(),
            slug: p.slug(),
            category: p.category().key(),
            number: p.number(),
            cover: data.cover,
            alt: data.alt,
            meta: data.card_meta,
            title: data.title,
            summary: data.card_summary,
            status: data.card_status,
        }
    }
}
struct CaseView {
    data: Case,
    next_path: String,
    next_title: &'static str,
}
#[derive(Template)]
#[template(path = "layout.html")]
struct Layout {
    runtime: String,
    page: Page,
    lang: &'static str,
    is_id: bool,
    origin: &'static str,
    alternate: String,
    nav: Vec<NavItem>,
    cards: Vec<Card>,
    featured: Vec<Card>,
    view_project: &'static str,
    prefix: &'static str,
    case_view: Option<CaseView>,
    meta: Option<Meta>,
    canonical: String,
    english_url: String,
    indonesian_url: String,
    all_projects: &'static str,
    details_label: &'static str,
    toc_label: &'static str,
    next_label: &'static str,
}
fn render(route: Route, runtime: &str) -> Result<String, askama::Error> {
    let locale = route.locale;
    let id = locale.is_id();
    let case_view = match route.page {
        Page::Project(project) => {
            let next = project.next();
            Some(CaseView {
                data: case(locale, project),
                next_path: Route {
                    locale,
                    page: Page::Project(next),
                }
                .path(),
                next_title: case(locale, next).title,
            })
        }
        _ => None,
    };
    let nav = [
        (Page::Home, "Home", "Beranda"),
        (Page::Work, "Projects", "Proyek"),
        (Page::About, "About", "Tentang"),
        (Page::Contact, "Contact", "Kontak"),
    ]
    .into_iter()
    .map(|(page, en, ind)| NavItem {
        path: Route { locale, page }.path(),
        label: if id { ind } else { en },
        active: route.page.section() == page,
    })
    .collect();
    Layout {
        runtime: runtime.into(),
        page: route.page,
        lang: locale.code(),
        is_id: id,
        origin: ORIGIN,
        alternate: route.alternate(),
        nav,
        cards: Project::ALL
            .into_iter()
            .map(|p| Card::new(locale, p))
            .collect(),
        featured: [Project::PredictiveMaintenance, Project::Ratze]
            .into_iter()
            .map(|p| Card::new(locale, p))
            .collect(),
        view_project: if id { "Lihat proyek" } else { "View project" },
        prefix: locale.prefix(),
        case_view,
        meta: metadata(route),
        canonical: format!("{ORIGIN}{}", route.path()),
        english_url: format!(
            "{ORIGIN}{}",
            Route {
                locale: Locale::En,
                page: route.page
            }
            .path()
        ),
        indonesian_url: format!(
            "{ORIGIN}{}",
            Route {
                locale: Locale::Id,
                page: route.page
            }
            .path()
        ),
        all_projects: if id { "Semua proyek" } else { "All projects" },
        details_label: if id {
            "Detail proyek"
        } else {
            "Project details"
        },
        toc_label: if id {
            "Bagian proyek"
        } else {
            "Project sections"
        },
        next_label: if id {
            "Proyek berikutnya"
        } else {
            "Next project"
        },
    }
    .render()
}
fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if entry.file_type()?.is_file() {
            fs::copy(entry.path(), target)?;
        } else {
            return Err(io::Error::other(format!(
                "Unexpected asset type: {}",
                entry.path().display()
            )));
        }
    }
    Ok(())
}
/// Generate the complete static site into a dedicated output directory.
pub fn generate(out: &Path, runtime: &str) -> BuildResult<usize> {
    if runtime.len() != 64
        || !runtime
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid runtime digest").into());
    }
    fs::create_dir_all(out)?;
    copy_tree(Path::new("assets"), out)?;
    for route in Route::all() {
        let dir = out.join(route.path().trim_matches('/'));
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("index.html"), render(route, runtime)?)?;
    }
    fs::write(
        out.join("404.html"),
        render(
            Route {
                locale: Locale::En,
                page: Page::Missing,
            },
            runtime,
        )?,
    )?;
    fs::write(
        out.join("robots.txt"),
        format!("User-agent: *\nAllow: /\nSitemap: {ORIGIN}/sitemap.xml\n"),
    )?;
    let sitemap = Route::all()
        .map(|r| format!("<url><loc>{ORIGIN}{}</loc></url>", r.path()))
        .collect::<String>();
    fs::write(
        out.join("sitemap.xml"),
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{sitemap}</urlset>"
        ),
    )?;
    Ok(Route::all().count())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rendered_routes() {
        for route in Route::all() {
            let s = render(route, &"a".repeat(64)).unwrap();
            assert!(!s.contains("{{"));
            assert!(!s.contains("/_next/"));
            assert_eq!(s.matches("aria-current=\"page\"").count(), 1);
            assert_eq!(s.matches("<script").count(), 1);
            assert!(s.contains(&format!("/wasm/{}/boot.js", "a".repeat(64))));
            assert!(s.contains(&format!("/wasm/{}/style.css", "a".repeat(64))));
            assert!(s.contains("index, follow"));
            assert!(!s.contains("noindex"));
            assert!(s.contains(&format!(
                "rel=\"canonical\" href=\"{ORIGIN}{}\"",
                route.path()
            )));
            assert!(s.contains(&format!(
                "class=\"locale-switch\" href=\"{}\"",
                route.alternate()
            )));
        }
    }
    #[test]
    fn missing_page() {
        let s = render(
            Route {
                locale: Locale::En,
                page: Page::Missing,
            },
            &"a".repeat(64),
        )
        .unwrap();
        assert!(s.contains("href=\"/id/\""));
        assert!(!s.contains("aria-current=\"page\""));
        assert!(s.contains("noindex, nofollow"));
    }
    #[test]
    fn content_integrity() {
        for locale in Locale::ALL {
            for p in Project::ALL {
                let c = case(locale, p);
                assert!(!c.title.is_empty());
                assert_eq!(c.facts.len(), 5);
                assert!((2..=3).contains(&c.sections.len()));
                for (i, s) in c.sections.iter().enumerate() {
                    assert_eq!(s.anchor, format!("part-{}", i + 1));
                    assert!(!s.paragraphs.is_empty());
                }
                assert!(
                    Path::new("assets")
                        .join(c.cover.trim_start_matches('/'))
                        .is_file()
                );
            }
        }
    }
}
