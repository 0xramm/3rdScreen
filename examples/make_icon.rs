//! Regenerates assets/icon.ico from the SVG logos. Run after editing a logo:
//!   cargo run --example make_icon
fn render(svg: &str, size: u32) -> ico::IconImage {
    let tree = resvg::usvg::Tree::from_str(&std::fs::read_to_string(svg).unwrap(), &Default::default(), &Default::default()).unwrap();
    let mut pix = resvg::tiny_skia::Pixmap::new(size, size).unwrap();
    let s = size as f32 / tree.size().width();
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(s, s), &mut pix.as_mut());
    // tiny-skia is premultiplied; .ico wants straight alpha
    let rgba = pix.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
    ico::IconImage::from_rgba_data(size, size, rgba)
}

fn main() {
    let mut dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16, 20, 24, 32, 40, 48, 64, 96, 128, 256] {
        let svg = if size <= 20 { "assets/logo-small.svg" } else { "assets/logo.svg" };
        let img = render(svg, size);
        // previews to eyeball the result
        img.write_png(std::fs::File::create(format!("target/icon-{size}.png")).unwrap()).unwrap();
        dir.add_entry(ico::IconDirEntry::encode(&img).unwrap());
    }
    dir.write(std::fs::File::create("assets/icon.ico").unwrap()).unwrap();
    println!("wrote assets/icon.ico");
}
