#![forbid(unsafe_code)]
use std::{fs, io, path::Path};

const ORIGIN: &str = "https://rust-portfolio.greyghst.my.id";
const PROJECTS: [&str; 5] = [
    "environmental-monitoring",
    "predictive-maintenance",
    "sensor-health",
    "ratze-robotics",
    "personal-portfolio",
];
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
            return Err(io::Error::other("unexpected asset type"));
        }
    }
    Ok(())
}
fn template(name: &str) -> io::Result<String> {
    fs::read_to_string(Path::new("templates").join(format!("{name}.html")))
}
fn routes() -> Vec<String> {
    let mut paths = Vec::new();
    for prefix in ["", "/id"] {
        for page in ["/", "/about/", "/contact/", "/work/"] {
            paths.push(format!("{prefix}{page}"));
        }
        paths.extend(PROJECTS.iter().map(|p| format!("{prefix}/work/{p}/")));
    }
    paths
}
fn key(path: &str) -> String {
    if path == "/" {
        "home".into()
    } else {
        path.trim_matches('/').replace('/', "--")
    }
}
fn render(path: &str, origin: &str, missing: bool) -> io::Result<String> {
    let id = path.starts_with("/id/");
    let lang = if id { "id" } else { "en" };
    let prefix = if id { "/id" } else { "" };
    let en = if id { &path[3..] } else { path };
    let alternate = if missing {
        "/id/".into()
    } else if id {
        en.into()
    } else {
        format!("/id{en}")
    };
    let name = if missing { "404".into() } else { key(path) };
    let head = template(&format!("{name}.head"))?.replace("{{ORIGIN}}", origin);
    let mut header = template(&format!("header-{lang}"))?.replace("{{ALTERNATE}}", &alternate);
    if !missing {
        let nav = if en.starts_with("/work/") {
            "/work/"
        } else {
            en
        };
        let from = format!("<a href=\"{prefix}{nav}\">");
        let to = format!("<a href=\"{prefix}{nav}\" aria-current=\"page\">");
        // Only primary navigation: the first matching plain anchor.
        header = header.replacen(&from, &to, 1);
    }
    let body = template(&name)?;
    let footer = template(&format!("footer-{lang}"))?;
    let cursor = template("cursor")?;
    // A duplicate experimental site is noindex to avoid competing with the canonical portfolio.
    Ok(format!(
        "<!doctype html><html lang=\"{lang}\"><head>{head}<meta name=\"robots\" content=\"noindex, nofollow\"><link rel=\"stylesheet\" href=\"/style.css\"><link rel=\"preload\" as=\"font\" href=\"/fonts/inter.woff2\" type=\"font/woff2\" crossorigin><link rel=\"preload\" as=\"font\" href=\"/fonts/space-grotesk.woff2\" type=\"font/woff2\" crossorigin><script type=\"module\" src=\"/boot.js\"></script></head><body>{header}<main id=\"main\" tabindex=\"-1\">{body}</main>{footer}{cursor}</body></html>"
    ))
}
fn main() -> io::Result<()> {
    let out = Path::new("dist");
    fs::create_dir_all(out)?;
    copy_tree(Path::new("assets"), out)?;
    let paths = routes();
    for route in &paths {
        let target = out.join(route.trim_matches('/')).join("index.html");
        fs::create_dir_all(target.parent().expect("route parent"))?;
        fs::write(target, render(route, ORIGIN, false)?)?;
    }
    fs::write(out.join("404.html"), render("/", ORIGIN, true)?)?;
    fs::write(out.join("robots.txt"), "User-agent: *\nDisallow: /\n")?;
    let sitemap = paths
        .iter()
        .map(|r| format!("<url><loc>{ORIGIN}{r}</loc></url>"))
        .collect::<String>();
    fs::write(
        out.join("sitemap.xml"),
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{sitemap}</urlset>"
        ),
    )?;
    // Generated bootstrap only; all state and interaction logic is in Rust/WASM.
    fs::write(
        out.join("boot.js"),
        "import init from './wasm/grey_portfolio_rust.js';\ninit().catch(console.error);\n",
    )?;
    println!("Generated {} routes and 404", paths.len());
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_coverage() {
        let r = routes();
        assert_eq!(r.len(), 18);
        for p in r {
            let s = render(&p, ORIGIN, false).unwrap();
            assert!(!s.contains("{{"));
            assert!(!s.contains("/_next/"));
            assert!(s.contains("aria-current=\"page\""));
            assert_eq!(s.matches("<script").count(), 1);
            assert!(s.contains("noindex, nofollow"));
        }
    }
    #[test]
    fn not_found() {
        let s = render("/", ORIGIN, true).unwrap();
        assert!(s.contains("href=\"/id/\""));
        assert!(!s.contains("aria-current=\"page\""));
    }
}
