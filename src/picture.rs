use anyhow::{Context, Result, ensure};
use std::io::Cursor;

pub const WINDOW: &[u8] = include_bytes!("../assets/window-icon.png");
#[cfg(target_os = "macos")]
pub const TRAY: &[u8] = include_bytes!("../assets/tray-macos.png");
#[cfg(not(target_os = "macos"))]
pub const TRAY: &[u8] = include_bytes!("../assets/tray.png");

pub struct Picture {
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

pub fn decode(file: &[u8]) -> Result<Picture> {
    let mut reader = png::Decoder::new(Cursor::new(file)).read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size().context("The picture is too big.")?];
    let info = reader.next_frame(&mut pixels)?;
    ensure!(info.color_type == png::ColorType::Rgba, "The picture has no transparency.");
    Ok(Picture { pixels, width: info.width, height: info.height })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_pictures_are_readable() {
        for file in [WINDOW, TRAY] {
            let picture = decode(file).unwrap();
            assert_eq!(picture.pixels.len() as u32, picture.width * picture.height * 4);
        }
    }
}
