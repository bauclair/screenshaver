// Screenshaver build script.
// The libdecor diagnostic and production bridge are enabled independently by Cargo features.
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

fn main() {
    #[cfg(target_os = "linux")]
    println!("cargo:rustc-link-lib=GL");

    println!("cargo:rerun-if-changed=src/test_libdecor_native.c");

    println!("cargo:rerun-if-changed=src/windowshader_libdecor_bridge.c");

    embed_bundled_shaders().expect("Unable to embed bundled Screenshaver shaders");

    if std::env::var_os("CARGO_FEATURE_LIBDECOR_TEST").is_some() {
        build_libdecor_test();
    }
    if std::env::var_os("CARGO_FEATURE_LIBDECOR_BRIDGE").is_some() {
        build_libdecor_bridge();
    }
}

fn build_libdecor_test() {
    // Suppress pkg-config's automatic linker directives so the static C
    // diagnostic archive is placed before its shared-library dependencies.
    let decor = pkg_config::Config::new()
        .cargo_metadata(false)
        .probe("libdecor-0")
        .expect("libdecor-0 development files not found");

    let wayland = pkg_config::Config::new()
        .cargo_metadata(false)
        .probe("wayland-client")
        .expect("wayland-client development files not found");

    let mut compiler = cc::Build::new();
    compiler.file("src/test_libdecor_native.c");

    for path in decor.include_paths.iter().chain(wayland.include_paths.iter()) {
        compiler.include(path);
    }

    compiler.compile("screenshaver_libdecor_test");

    for path in decor.link_paths.iter().chain(wayland.link_paths.iter()) {
        println!("cargo:rustc-link-search=native={}", path.display());
    }

    println!("cargo:rustc-link-lib=dylib=decor-0");
    println!("cargo:rustc-link-lib=dylib=wayland-client");
    println!("cargo:rustc-link-lib=dylib=m");
}

// Build the native libdecor bridge used by the opt-in production Windowshader backend.
fn build_libdecor_bridge() {
    let decor = pkg_config::Config::new().cargo_metadata(false)
        .probe("libdecor-0").expect("libdecor-0 development files not found");
    let wayland = pkg_config::Config::new().cargo_metadata(false)
        .probe("wayland-client").expect("wayland-client development files not found");
    let mut compiler = cc::Build::new();
    let egl = pkg_config::Config::new().cargo_metadata(false)
        .probe("egl").expect("EGL development files not found");
    let wayland_egl = pkg_config::Config::new().cargo_metadata(false)
        .probe("wayland-egl").expect("wayland-egl development files not found");
    compiler.file("src/windowshader_libdecor_bridge.c");
    for path in decor.include_paths.iter().chain(wayland.include_paths.iter())
        .chain(egl.include_paths.iter())
        .chain(wayland_egl.include_paths.iter()) {
        compiler.include(path);
    }
    compiler.compile("screenshaver_libdecor_bridge");
    for path in decor.link_paths.iter().chain(wayland.link_paths.iter())
        .chain(egl.link_paths.iter())
        .chain(wayland_egl.link_paths.iter()) {
        println!("cargo:rustc-link-search=native={}", path.display());
    }
    println!("cargo:rustc-link-lib=dylib=decor-0");
    println!("cargo:rustc-link-lib=dylib=wayland-client");
    println!("cargo:rustc-link-lib=dylib=wayland-egl");
    println!("cargo:rustc-link-lib=dylib=EGL");
    println!("cargo:rustc-link-lib=dylib=GL");
}


// Build the manifest from the supplied source tree. The installed executable
// can then seed user files even when the build directory is gone.
fn embed_bundled_shaders() -> io::Result<()> {
    println!("cargo:rerun-if-changed=assets/shaders");
    let project = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let output = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let mut names = Vec::new();
    match fs::read_dir(project.join("assets/shaders")) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry?;
                if !entry.file_type()?.is_file() {
                    continue;
                }
                let path = entry.path();
                let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
                    continue;
                };
                if !["glsl", "fs", "shaver"].iter().any(|supported| extension.eq_ignore_ascii_case(supported)) {
                    continue;
                }
                let name = entry.file_name().into_string().map_err(|name| {
                    io::Error::new(io::ErrorKind::InvalidData, format!("Invalid shader filename: {name:?}"))
                })?;
                // default.glsl has its own initialization and database fallback.
                if name.eq_ignore_ascii_case("default.glsl") || name.contains("._gen") {
                    continue;
                }
                names.push(name);
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    names.sort_unstable();

    let mut manifest = fs::File::create(output.join("bundled_shaders.rs"))?;
    writeln!(manifest, "&[")?;
    for name in names {
        writeln!(
            manifest,
            "    ({name:?}, include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/assets/shaders/\", {name:?}))),"
        )?;
    }
    writeln!(manifest, "]")
}
