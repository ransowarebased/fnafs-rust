use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

fn walk(root: &Path, dir: &Path, files: &mut Vec<(String, PathBuf)>) {
    for item in fs::read_dir(dir).expect("asset directory") {
        let path = item.unwrap().path();
        if path.is_dir() {
            walk(root, &path, files);
        } else {
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            files.push((name, path));
        }
    }
}

fn find_rc_exe(arch: &str) -> Option<PathBuf> {
    if let Some(paths) = env::var_os("PATH") {
        for dir in env::split_paths(&paths) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let pf86 = env::var_os("ProgramFiles(x86)")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)"));
    let kits_bin = pf86.join("Windows Kits").join("10").join("bin");
    let mut candidates = Vec::new();
    if let Ok(entries) = fs::read_dir(&kits_bin) {
        for entry in entries.flatten() {
            let candidate = entry.path().join(arch).join("rc.exe");
            if candidate.is_file() {
                candidates.push(candidate);
            }
        }
    }
    candidates.sort();
    candidates.pop()
}

fn embed_windows_icon(manifest_dir: &Path, out: &Path) {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }
    println!("cargo:rerun-if-changed=src/main.rs");
    if !manifest_dir.join("src/main.rs").is_file() {
        return;
    }
    let ico = manifest_dir.join("art").join("armored-bear-2.ico");
    if !ico.is_file() {
        return;
    }
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86") => "x86",
        Ok("aarch64") => "arm64",
        _ => "x64",
    };
    let rc_exe =
        find_rc_exe(arch).expect("Windows SDK rc.exe is required to embed armored-bear-2.ico");
    let rc_path = out.join("app.rc");
    let res_path = out.join("app.res");
    let ico_escaped = ico.to_string_lossy().replace('\\', "/");
    let rc_content = format!(
        r#"1 ICON "{ico_escaped}"
1 VERSIONINFO
FILEVERSION 0,1,0,0
PRODUCTVERSION 0,1,0,0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x00040004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "FileDescription", "FNAF 2 Rust"
            VALUE "ProductName", "FNAF 2 Rust"
            VALUE "InternalName", "FNAF 2 Rust"
            VALUE "OriginalFilename", "FNAF 2 Rust.exe"
            VALUE "FileVersion", "0.1.0.0"
            VALUE "ProductVersion", "0.1.0.0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#
    );
    fs::write(&rc_path, rc_content).unwrap();
    let status = Command::new(&rc_exe)
        .args(["/nologo", "/fo"])
        .arg(&res_path)
        .arg(&rc_path)
        .status()
        .expect("failed to launch rc.exe");
    if !status.success() {
        panic!("rc.exe failed with status {status}");
    }
    println!("cargo:rustc-link-arg-bin=fnaf2-rust={}", res_path.display());
}

fn has_dub_voice_tracks(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries
        .flatten()
        .any(|entry| entry.path().extension().and_then(|e| e.to_str()) == Some("flac"))
}

fn write_embedded_pack(out: &Path, files: Vec<(String, PathBuf)>) {
    let mut blob = fs::File::create(out.join("assets.pack")).unwrap();
    let mut code = String::from(
        "static BLOB: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/assets.pack\"));\nstatic FILES: &[(&str, usize, usize)] = &[\n",
    );
    let mut offset = 0usize;
    for (name, path) in files {
        let bytes = fs::read(&path).unwrap();
        code.push_str(&format!("({name:?}, {offset}, {}),\n", bytes.len()));
        blob.write_all(&bytes).unwrap();
        offset += bytes.len();
    }
    code.push_str(
        "];\npub fn file(name: &str) -> Option<&'static [u8]> { let i = FILES.binary_search_by_key(&name, |e| e.0).ok()?; let (_, offset, len) = FILES[i]; Some(&BLOB[offset..offset + len]) }\n",
    );
    fs::write(out.join("embedded_assets.rs"), code).unwrap();
}

fn main() {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rerun-if-env-changed=FNAF_ASSETS");
    let explicit_assets = env::var_os("FNAF_ASSETS").map(PathBuf::from);
    let root = explicit_assets
        .clone()
        .unwrap_or_else(|| manifest_dir.join("assets-lossless"));

    println!("cargo:rustc-check-cfg=cfg(custom_window_icon)");
    println!("cargo:rerun-if-changed=art");
    if [16, 32, 64].iter().all(|size| {
        manifest_dir
            .join(format!("art/armored-bear-2-{size}.rgba"))
            .is_file()
    }) {
        println!("cargo:rustc-cfg=custom_window_icon");
    }

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed={}", root.display());
    embed_windows_icon(&manifest_dir, &out);

    let mut files = Vec::new();
    if !root.join("manifest.json").is_file() {
        if env::var("PROFILE").as_deref() == Ok("release") || explicit_assets.is_some() {
            panic!("Place FiveNightsatFreddys2.exe beside build.ps1 and run that script");
        }
        println!(
            "cargo:warning=Missing assets-lossless/manifest.json; writing empty embedded asset pack for non-release build"
        );
        write_embedded_pack(&out, files);
        return;
    }

    walk(&root, &root, &mut files);

    println!("cargo:rerun-if-changed=dub-voice");
    println!("cargo:rerun-if-changed=tools/generate_ptbr_dub.py");
    if manifest_dir.join("assets/sounds").is_dir() {
        println!("cargo:rerun-if-changed=assets/sounds");
    }
    println!("cargo:rerun-if-env-changed=PYTHON");

    let dub_script = manifest_dir.join("tools/generate_ptbr_dub.py");
    let dub_voice_dir = manifest_dir.join("dub-voice");
    if dub_script.is_file() && has_dub_voice_tracks(&dub_voice_dir) {
        let mixes = out.join("dub-ptbr");
        let python = env::var_os("PYTHON").unwrap_or_else(|| "python".into());
        let status = Command::new(python)
            .args(["-B", "tools/generate_ptbr_dub.py", "--out"])
            .arg(&mixes)
            .status()
            .expect("Install Python or set PYTHON to the interpreter path");
        assert!(
            status.success(),
            "PT-BR mix failed. Check FFmpeg and local sounds."
        );
        if mixes.is_dir() {
            for entry in fs::read_dir(&mixes).expect("dub-ptbr output directory") {
                let path = entry.unwrap().path();
                if path.extension().and_then(|e| e.to_str()) == Some("flac") {
                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        files.push((format!("dub-ptbr/{name}"), path));
                    }
                }
            }
        }
    }

    files.sort_by(|a, b| a.0.cmp(&b.0));
    write_embedded_pack(&out, files);
}
