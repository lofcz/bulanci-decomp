use anyhow::{bail, Result};
use bulanci_core::arena::content;
use std::path::PathBuf;

const HELP: &str =
    "arena_pack <content-directory|map.json> <output.pack>\narena_pack --inspect <input.pack>";

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    match args.as_slice() {
        [input, out] if input.as_os_str() == "--inspect" => {
            for (id, slug, name) in content::inspect(out)? {
                println!("{id:3}   {slug:28} {name}");
            }
        }
        [input, out] => {
            content::build(input, out)?;
            println!(
                "Wrote {} bytes to {}",
                std::fs::metadata(out)?.len(),
                out.display()
            );
        }
        [help] if help.as_os_str() == "--help" || help.as_os_str() == "-h" => println!("{HELP}"),
        _ => bail!("{HELP}"),
    }
    Ok(())
}
