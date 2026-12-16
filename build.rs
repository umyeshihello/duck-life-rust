//! Embeds every file under `assets/native/` into the game executable so the
//! release binary runs without an external assets directory.
use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn collect(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("could not read {}: {err}", dir.display()))
        .map(|entry| entry.expect("directory entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect(root, &path, out);
        } else if path.is_file() {
            let key = path
                .strip_prefix(root)
                .expect("asset under root")
                .components()
                .map(|part| part.as_os_str().to_str().expect("UTF-8 asset path"))
                .collect::<Vec<_>>()
                .join("/");
            out.push((key, path));
        }
    }
}

fn main() {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest_dir.join("assets").join("native");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", root.display());

    let mut files = Vec::new();
    collect(&root, &root, &mut files);
    files.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, path) in &files {
        if let Some(parent) = path.parent() {
            println!("cargo:rerun-if-changed={}", parent.display());
        }
    }

    let mut source = String::from(
        "/// Sorted by key so lookups can binary-search.\n\
         pub(crate) static EMBEDDED_ASSETS: &[(&str, &[u8])] = &[\n",
    );
    for (key, path) in &files {
        let absolute = path.to_str().expect("UTF-8 asset path");
        source.push_str(&format!("    ({key:?}, include_bytes!({absolute:?})),\n"));
    }
    source.push_str("];\n");

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("embedded_assets.rs");
    fs::write(out, source).expect("write embedded asset table");
}
