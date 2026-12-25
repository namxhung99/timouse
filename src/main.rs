#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod config;
mod engine;
mod import;
mod keys;
mod platform;
mod runtime;
mod smooth;

use std::fs::{self, File};
use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let _ = fs::create_dir_all(config::dir());
    // Held for the whole life of the process: one hook is enough.
    let lock = File::create(config::dir().join("instance.lock")).ok();
    let alone = lock.as_ref().is_none_or(|f| f.try_lock().is_ok());

    if let Some(i) = args.iter().position(|a| a == "--import") {
        if !alone {
            eprintln!("TiMouse is running: quit it first, or import from its Settings tab.");
            exit(1);
        }
        let Some(path) = args.get(i + 1) else {
            eprintln!("usage: timouse --import <BetterMouse.plist | config.json>");
            exit(2);
        };
        let result = fs::read(path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| app::import_bytes(&bytes, config::load()))
            .and_then(|got| config::save(&got.config).map_err(|e| e.to_string()).map(|_| got));
        match result {
            Ok(got) => {
                println!("Imported into {}", config::path().display());
                got.notes.iter().for_each(|n| println!("  note: {n}"));
            }
            Err(e) => {
                eprintln!("import failed: {e}");
                exit(1);
            }
        }
        return;
    }

    if !alone {
        // Ask the running copy to show its window.
        let _ = fs::write(config::dir().join("show"), b"");
        return;
    }
    app::run(args.iter().any(|a| a == "--hidden"));
}
