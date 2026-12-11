#![forbid(unsafe_code)]
use std::{error::Error, io, path::PathBuf};
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let out = args
        .next()
        .map_or_else(|| PathBuf::from("dist"), PathBuf::from);
    if args.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: generate [output-directory]",
        )
        .into());
    }
    let runtime = std::env::var("PORTFOLIO_RUNTIME")?;
    let count = grey_portfolio_rust::site::generate(&out, &runtime)?;
    println!("Generated {count} routes and 404");
    Ok(())
}
