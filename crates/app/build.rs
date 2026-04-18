use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn find_workspace_root() -> PathBuf {
    let mut dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    loop {
        let cargo_toml = dir.join("Cargo.toml");

        if cargo_toml.exists()
            && let Ok(contents) = fs::read_to_string(&cargo_toml)
            && contents.contains("[workspace]")
        {
            return dir;
        }

        if !dir.pop() {
            panic!("Workspace root not found");
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=../../migrations");

    if !env::var("PROFILE").unwrap().contains("release") {
        return;
    }

    println!("cargo:warning=building frontend");

    let pnpm = if cfg!(windows) { "pnpm.cmd" } else { "pnpm" };

    let workspace_dir = find_workspace_root();
    let frontend_dir = workspace_dir.join("frontend");

    let frontend_modules = frontend_dir.join("node_modules");

    // println!("cargo:warning={}", workspace_dir.to_str().unwrap());

    if !frontend_modules.exists() {
        println!("cargo:warning=install frontend");

        let status = Command::new(pnpm)
            .args(["--dir", "../../frontend", "install"])
            .status()
            .expect("pnpm not found");

        if !status.success() {
            panic!("pnpm install failed");
        }
    } else if Path::new("../../frontend/build").exists() {
        println!("cargo:warning=rebuild frontend");

        println!("cargo:rerun-if-changed=../../frontend/src");
        println!("cargo:rerun-if-changed=../../frontend/package.json");
    }

    let status = Command::new(pnpm)
        .args(["--dir", "../../frontend", "build"])
        .status()
        .expect("pnpm not found");

    if !status.success() {
        panic!("frontend build failed");
    }
}
