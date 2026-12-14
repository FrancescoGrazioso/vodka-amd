//! vodka-amd: `prepare-pipelines`, the long part of a first start without the
//! title.
//!
//! The title creates some 90,000 pipelines. The list of them is kept from
//! earlier runs, and a start makes the ones the cache lacks while the title
//! stands at its menu: after an update that changes the translations, that is
//! all of them, a quarter of an hour on an RX 7800 XT. This makes them
//! beforehand, through the same code and with the same settings, so the next
//! start finds them on disk. It needs the list of at least one earlier run; a
//! pipeline the title creates for the first time is still made in play.

use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};

pub fn run(exe: &Path) -> Result<()> {
    larp_loader::report_unhandled_crashes();
    let cfg = larp_core::Config::load()?;
    // The same order as `run::run`: the caches, our shaders, the settings
    // file (screen effects left out change the translations), the device.
    larp_hle::modules::d3d12x::use_shader_cache(cfg.cache_subdir("shaders")?);
    larp_hle::modules::d3d12x::shader_replace::open().map_err(anyhow::Error::msg)?;
    let title_dir = exe.parent().unwrap_or(Path::new("."));
    let manifest = title_dir.join("MicrosoftGame.config");
    let manifest = std::fs::read_to_string(&manifest).with_context(|| format!("reading {}", manifest.display()))?;
    let title = larp_hle::runtime::Title::from_manifest(&manifest);
    let storage = cfg.data_subdir(&format!("{:08X}/storage", title.id))?;
    larp_hle::runtime::set_title(larp_hle::runtime::Title { storage, ..title });
    larp_hle::settings::load(larp_hle::runtime::title().settings_file());
    println!("cache_dir      {}", cfg.cache_dir.display());

    let began = Instant::now();
    let mut said = None::<Instant>;
    let done = larp_gpu::pipeline::prepare_listed(|done, waiting| {
        if said.is_none_or(|at| at.elapsed() >= Duration::from_secs(10)) {
            said = Some(Instant::now());
            println!("PIPELINES {done}/{} after {} s", done + waiting, began.elapsed().as_secs());
        }
    })
    .map_err(anyhow::Error::msg)?;
    println!(
        "prepared       {} compiled, {} loaded, {} on disk already, in {} s",
        done.made,
        done.loaded,
        done.passed_over,
        began.elapsed().as_secs()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    #[test]
    fn the_command_takes_the_titles_executable() {
        let parse = |args: &[&str]| crate::Cli::try_parse_from(args);
        assert!(parse(&["vodka", "prepare-pipelines", "title.exe"]).is_ok());
        assert!(parse(&["vodka", "prepare-pipelines"]).is_err());
    }
}
