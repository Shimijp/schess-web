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
    let forms = [
        r#"<path d="M16 39Q16 32 23 28L24 24A9 9 0 1 1 36 24L37 28Q44 32 44 39Z"/><path d="M22 27H38" stroke="accent" fill="none"/>"#,
        r#"<path d="M14 41C14 31 28 28 28 21L21 26L12 29L8 23L18 12L18 5L26 10L29 5Q50 14 46 41Z"/><path d="M31 12Q41 20 39 35M13 24L15 23" stroke="accent" fill="none"/><circle cx="22" cy="17" r="1.9" fill="accent" stroke="none"/>"#,
        r#"<circle cx="30" cy="8" r="4"/><path d="M15 41Q17 35 23 32C11 24 21 16 30 10C39 16 49 24 37 32Q43 35 45 41Z"/><path d="M36 16L28 25M22 32H38" stroke="accent" fill="none"/>"#,
        r#"<path d="M15 41L19 34V23L13 18V8H21V14H26V8H34V14H39V8H47V18L41 23V34L45 41Z"/><path d="M19 22H41M19 34H41" stroke="accent"/>"#,
        r#"<path d="M16 41L9 18L21 27L19 13L27 25L30 9L33 25L41 13L39 27L51 18L44 41Z"/><circle cx="9" cy="17" r="3"/><circle cx="19" cy="12" r="3"/><circle cx="30" cy="8" r="3"/><circle cx="41" cy="12" r="3"/><circle cx="51" cy="17" r="3"/><path d="M16 35Q30 31 44 35" stroke="accent" fill="none"/>"#,
        r#"<path d="M30 4V16M24 9H36" stroke-width="4"/><path d="M16 41L10 27C6 16 17 14 23 21Q30 7 37 21C43 14 54 16 50 27L44 41Z"/><path d="M22 21L26 30M38 21L34 30M16 35Q30 31 44 35" stroke="accent" fill="none"/>"#,
    ];
    for (side, fill, accent) in [("w", "#fffdf4", "#19211f"), ("b", "#202624", "#ced5ca")] {
        for (piece, form) in forms.iter().enumerate() {
            let width = if piece == 0 { 0.87 } else { 1.0 };
            let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="60" height="60" fill="{fill}" stroke="#111715" stroke-width="2.6" stroke-linejoin="round" stroke-linecap="round">
            {form}
            <g transform="translate(30 0) scale({width} 1) translate(-30 0)">
            <path d="M12 53Q9 53 10 49L16 40H44L50 49Q51 53 48 53Z"/>
            <path d="M15 46H45" stroke="accent" stroke-width="2"/>
            </g></svg>"##).replace("accent",accent);
            bake(&format!("{side}{piece}"), &svg, 192);
        }
    }
    for (name, path) in [
        (
            "chip",
            "M5 5H19V19H5Z M9 9H15V15H9Z M9 2V5M15 2V5M9 19V22M15 19V22M2 9H5M2 15H5M19 9H22M19 15H22",
        ),
        (
            "user",
            "M16 8A4 4 0 1 1 8 8A4 4 0 1 1 16 8 M4 21C4 13 20 13 20 21",
        ),
        (
            "flip",
            "M3 10V7Q3 5 5 5H19L16 2M19 5L16 8M21 14V17Q21 19 19 19H5L8 22M5 19L8 16",
        ),
        ("undo", "M4 10H14A6 6 0 0 1 20 16V19M9 5L4 10L9 15"),
        ("plus", "M5 12H19M12 5V19"),
        ("list", "M9 6H21M9 12H21M9 18H21M3 6H4M3 12H4M3 18H4"),
        ("link", "M6 18L18 6M7 6H18V17"),
        ("minus", "M5 12H19"),
        ("code", "M7 7L2 12L7 17M17 7L22 12L17 17M14 4L10 20"),
        (
            "tune",
            "M3 7H7M11 7H21M3 17H13M17 17H21M11 7A2 2 0 1 1 7 7A2 2 0 1 1 11 7M17 17A2 2 0 1 1 13 17A2 2 0 1 1 17 17",
        ),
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
