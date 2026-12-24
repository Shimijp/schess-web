use resvg::{tiny_skia, usvg};
use std::{env, fs, path::PathBuf};

// Bake the vector artwork into premultiplied RGBA textures at compile time.
fn bake(name: &str, svg: &str, pixels: u32) {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).unwrap();
    let mut image = tiny_skia::Pixmap::new(pixels, pixels).unwrap();
    let scale = pixels as f32 / tree.size().width();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut image.as_mut(),
    );
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(name),
        image.data(),
    )
    .unwrap();
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_ARCH").unwrap() != "wasm32" {
        return;
    }
    println!("cargo:rerun-if-changed=assets/meridian_shaded");
    println!("cargo:rerun-if-changed=web/knight.svg");
    for side in ["w", "b"] {
        for (index, piece) in "pnbrqk".chars().enumerate() {
            let path = format!("assets/meridian_shaded/{side}{piece}.svg");
            let svg = fs::read_to_string(path).unwrap();
            bake(&format!("{side}{index}"), &svg, 192);
        }
    }
    for (name, path) in [
        (
            "flip",
            "M3 10V7Q3 5 5 5H19L16 2M19 5L16 8M21 14V17Q21 19 19 19H5L8 22M5 19L8 16",
        ),
        (
            "flag",
            "M5 21V4M5 5Q8 2 13 5Q17 7 20 4V14Q17 17 13 15Q8 12 5 15",
        ),
        (
            "sliders",
            "M3 7H7M11 7H21M3 17H13M17 17H21M11 7A2 2 0 1 1 7 7A2 2 0 1 1 11 7M17 17A2 2 0 1 1 13 17A2 2 0 1 1 17 17",
        ),
        (
            "bot",
            "M12 3V6M8 3H16M2 12V15M22 12V15M8 6H16Q20 6 20 10V16Q20 20 16 20H8Q4 20 4 16V10Q4 6 8 6ZM9 11V13M15 11V13M10 16H14",
        ),
        (
            "human",
            "M16 8A4 4 0 1 1 8 8A4 4 0 1 1 16 8M4 21C4 13 20 13 20 21Z",
        ),
        (
            "clock",
            "M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12M12 7V12L15 14",
        ),
        ("undo", "M4 10H14A6 6 0 0 1 20 16V19M9 5L4 10L9 15"),
        ("plus", "M5 12H19M12 5V19"),
        ("list", "M9 6H21M9 12H21M9 18H21M3 6H4M3 12H4M3 18H4"),
        ("link", "M6 18L18 6M7 6H18V17"),
        ("first", "M6 5V19M18 5L11 12L18 19"),
        ("back", "M15 5L8 12L15 19"),
        ("forward", "M9 5L16 12L9 19"),
        ("last", "M18 5V19M6 5L13 12L6 19"),
    ] {
        bake(
            name,
            &format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><path fill="none" stroke="white" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="{path}"/></svg>"#
            ),
            64,
        );
    }
    bake("logo", include_str!("web/knight.svg"), 128);
}
