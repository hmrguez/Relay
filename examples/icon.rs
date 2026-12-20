use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::{Options, Tree},
};
use std::{fs, path::Path};
fn main() -> anyhow::Result<()> {
    let dir = Path::new("target/Relay.iconset");
    fs::create_dir_all(dir)?;
    let tree = Tree::from_str(include_str!("../Relay.svg"), &Options::default())?;
    for side in [16, 32, 128, 256, 512] {
        for factor in [1, 2] {
            let n = side * factor;
            let mut px = Pixmap::new(n, n).unwrap();
            let scale = n as f32 / 1024.;
            resvg::render(&tree, Transform::from_scale(scale, scale), &mut px.as_mut());
            let suffix = if factor == 2 { "@2x" } else { "" };
            px.save_png(dir.join(format!("icon_{side}x{side}{suffix}.png")))?;
        }
    }
    Ok(())
}
