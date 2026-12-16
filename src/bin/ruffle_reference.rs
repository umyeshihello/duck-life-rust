use std::{
    env,
    path::{Path, PathBuf},
    process::{self, Command},
};

const GAME_FILE: &str = "assets/Duck Life 1.swf";

fn resource_path(exe_dir: &Path, relative: &str) -> PathBuf {
    let beside_exe = exe_dir.join(relative);
    if beside_exe.exists() {
        return beside_exe;
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn main() {
    let exe = env::current_exe().unwrap_or_else(|e| {
        eprintln!("Could not locate this executable: {e}");
        process::exit(1);
    });
    let exe_dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let arch_dir = match env::consts::ARCH {
        "x86_64" => "vendor/ruffle-x86_64/ruffle",
        "aarch64" => "vendor/ruffle-aarch64/ruffle",
        other => {
            eprintln!("No bundled Ruffle player for {other}. See README.md.");
            process::exit(1);
        }
    };

    let ruffle = resource_path(exe_dir, arch_dir);
    let game = resource_path(exe_dir, GAME_FILE);
    if !ruffle.is_file() || !game.is_file() {
        eprintln!(
            "Missing bundled player or game file. Keep assets/ and vendor/ beside the executable."
        );
        process::exit(1);
    }

    let status = Command::new(&ruffle)
        .arg(&game)
        .args(env::args_os().skip(1))
        .status()
        .unwrap_or_else(|e| {
            eprintln!("Could not start Ruffle at {}: {e}", ruffle.display());
            process::exit(1);
        });
    process::exit(status.code().unwrap_or(1));
}
