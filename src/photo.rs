//! A character from a photo, for the maker: the middle of the picture, cut to the head's shape, made a
//! little bolder, shrunk to the head's dots and painted with the pet colours; cartoon eyes on top so it can
//! blink, and a body in the colour of the bottom of the picture. Everything after that is the maker's: touch
//! it up, give it moves, keep it or export it.

use crate::prelude::*;

/// The head's size in dots (the maker's head).
pub(crate) const W: usize = 16;
pub(crate) const H: usize = 13;
/// Where the head is: '#' is the picture, 'K' its outline.
const SHAPE: [&str; H] = [
    "....KKKKKKKK....",
    "..KK########KK..",
    ".K############K.",
    "K##############K",
    "K##############K",
    "K##############K",
    "K##############K",
    "K##############K",
    "K##############K",
    "K##############K",
    ".K############K.",
    "..KK########KK..",
    "....KKKKKKKK....",
];
/// Cartoon eyes, where the maker's own face has them.
const EYES: [(usize, usize); 8] = [(5, 4), (5, 5), (6, 4), (6, 5), (5, 10), (5, 11), (6, 10), (6, 11)];

/// The pet colour closest to a colour, the way eyes see it; never the outline or eye letters.
pub(crate) fn nearest(rgb: (u8, u8, u8), palette: &[u8]) -> u8 {
    let (r, g, b) = (rgb.0 as i32, rgb.1 as i32, rgb.2 as i32);
    palette
        .iter()
        .copied()
        .filter(|c| !b"KE".contains(c))
        .min_by_key(|c| {
            let v = pet_color(*c).unwrap_or(0);
            let (vr, vg, vb) = ((v & 0xff) as i32, (v >> 8 & 0xff) as i32, (v >> 16 & 0xff) as i32); // a Windows colour: red is low
            let rm = (r + vr) / 2;
            (512 + rm) * (r - vr).pow(2) + 1024 * (g - vg).pow(2) + (767 - rm) * (b - vb).pow(2)
        })
        .unwrap_or(b'O')
}

/// Bolder colours: further from grey, and a little more contrast.
fn bolder((r, g, b): (u8, u8, u8)) -> (u8, u8, u8) {
    let grey = (r as f32 + g as f32 + b as f32) / 3.0;
    let push = |c: u8| {
        let c = grey + (c as f32 - grey) * 1.35;
        ((c - 128.0) * 1.15 + 128.0).clamp(0.0, 255.0) as u8
    };
    (push(r), push(g), push(b))
}

/// The head and the body's colour, from a picture `w` x `h` read through `at(x, y)`.
pub(crate) fn parts(w: u32, h: u32, at: &dyn Fn(u32, u32) -> (u8, u8, u8), palette: &[u8], eyes: bool) -> (Vec<Vec<u8>>, u8) {
    // the middle of the picture, in the head's proportions
    let want = W as f32 / H as f32;
    let (fw, fh) = (w as f32, h as f32);
    let (cw, ch) = if fw / fh < want { (fw, fw / want) } else { (fh * want, fh) };
    let (cw, ch) = (cw * 0.86, ch * 0.86);
    let (x0, y0) = ((fw - cw) / 2.0, (fh - ch) / 2.0);
    // each dot is the average of its patch of the picture
    let patch = |x: usize, y: usize| {
        let (ax, bx) = (x0 + cw * x as f32 / W as f32, x0 + cw * (x + 1) as f32 / W as f32);
        let (ay, by) = (y0 + ch * y as f32 / H as f32, y0 + ch * (y + 1) as f32 / H as f32);
        let step = ((bx - ax) / 4.0).max(1.0);
        let (mut sum, mut n) = ([0u32; 3], 0u32);
        let mut py = ay;
        while py < by {
            let mut px = ax;
            while px < bx {
                let c = at((px as u32).min(w - 1), (py as u32).min(h - 1));
                sum[0] += c.0 as u32;
                sum[1] += c.1 as u32;
                sum[2] += c.2 as u32;
                n += 1;
                px += step;
            }
            py += step;
        }
        let n = n.max(1);
        ((sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8)
    };
    let mut head: Vec<Vec<u8>> = SHAPE
        .iter()
        .enumerate()
        .map(|(y, row)| row.bytes().enumerate().map(|(x, c)| if c == b'#' { nearest(bolder(patch(x, y)), palette) } else { c }).collect())
        .collect();
    if eyes {
        for (y, x) in EYES {
            head[y][x] = b'E';
        }
    }
    // the body: the colour of the bottom of the picture
    let (mut sum, mut n) = ([0u32; 3], 0u32);
    for y in (h * 4 / 5..h).step_by(((h / 40).max(1)) as usize) {
        for x in (0..w).step_by(((w / 40).max(1)) as usize) {
            let c = at(x, y);
            sum[0] += c.0 as u32;
            sum[1] += c.1 as u32;
            sum[2] += c.2 as u32;
            n += 1;
        }
    }
    let n = n.max(1);
    let body = nearest(((sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8), palette);
    (head, if body == b'B' { b'T' } else { body })
}

/// The head and body colour from the picture file at `path`.
#[cfg(not(windows))]
pub(crate) fn from_file(path: &std::path::Path, palette: &[u8]) -> Result<(Vec<Vec<u8>>, u8), String> {
    let img = image::open(path).map_err(|e| format!("I could not open that picture ({e})."))?.to_rgb8();
    let (w, h) = img.dimensions();
    if w < 8 || h < 8 {
        return Err("That picture is too small.".into());
    }
    let at = |x: u32, y: u32| {
        let p = img.get_pixel(x, y);
        (p[0], p[1], p[2])
    };
    Ok(parts(w, h, &at, palette, true))
}

/// The same on Windows, which reads PNG, JPEG, BMP and GIF itself (GDI+): nothing to carry along.
#[cfg(windows)]
pub(crate) fn from_file(path: &std::path::Path, palette: &[u8]) -> Result<(Vec<Vec<u8>>, u8), String> {
    use windows_sys::Win32::Graphics::GdiPlus::{GdipBitmapGetPixel, GdipCreateBitmapFromFile, GdipDisposeImage, GdipGetImageHeight, GdipGetImageWidth, GdiplusShutdown, GdiplusStartup, GdiplusStartupInput, GpBitmap, GpImage};
    unsafe {
        let input = GdiplusStartupInput { GdiplusVersion: 1, DebugEventCallback: 0, SuppressBackgroundThread: 0, SuppressExternalCodecs: 0 };
        let mut token = 0usize;
        if GdiplusStartup(&mut token, &input, null_mut()) != 0 {
            return Err("Windows could not read pictures just now.".into());
        }
        let mut bmp: *mut GpBitmap = null_mut();
        let name = wide(&path.to_string_lossy());
        let out = if GdipCreateBitmapFromFile(name.as_ptr(), &mut bmp) != 0 || bmp.is_null() {
            Err("I could not open that picture.".to_string())
        } else {
            let (mut w, mut h) = (0u32, 0u32);
            GdipGetImageWidth(bmp as *mut GpImage, &mut w);
            GdipGetImageHeight(bmp as *mut GpImage, &mut h);
            let made = if w < 8 || h < 8 {
                Err("That picture is too small.".to_string())
            } else {
                let at = |x: u32, y: u32| {
                    let mut c = 0u32; // ARGB
                    GdipBitmapGetPixel(bmp, x as i32, y as i32, &mut c);
                    ((c >> 16) as u8, (c >> 8) as u8, c as u8)
                };
                Ok(parts(w, h, &at, palette, true))
            };
            GdipDisposeImage(bmp as *mut GpImage);
            made
        };
        GdiplusShutdown(token);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAL: &[u8] = b"KEiGwWSsILPpZRreCOoDdMHhlYyzAagjJbuUckqvFfTtxNnmVB";

    /// A made-up photo: an orange face on blue, white below.
    fn photo(x: u32, y: u32) -> (u8, u8, u8) {
        if y >= 330 {
            (250, 250, 250)
        } else if (100..300).contains(&x) && (60..300).contains(&y) {
            (240, 150, 70)
        } else {
            (60, 110, 220)
        }
    }

    #[test]
    fn a_photo_becomes_a_head_with_eyes_an_outline_and_its_colours() {
        let (head, body) = parts(400, 400, &photo, PAL, true);
        assert_eq!(head.len(), H);
        assert!(head.iter().all(|r| r.len() == W));
        assert_eq!(head.iter().flatten().filter(|c| **c == b'E').count(), 8);
        assert_eq!(head[0][4], b'K');
        assert_eq!(head[0][0], b'.');
        let mid = head[8][8];
        assert!(b"OozyCDse".contains(&mid), "the face is orange, got {}", mid as char);
        let edge = head[8][1];
        assert!(b"bUuckt".contains(&edge), "the sides are blue, got {}", edge as char);
        assert!(b"iWGw".contains(&body), "white below, got {}", body as char);
        assert!(head.iter().flatten().all(|c| *c == b'.' || PAL.contains(c)));
    }

    /// A picture file the way a camera would leave one (a BMP is simplest to write by hand).
    fn bmp(path: &std::path::Path, w: u32, h: u32, at: &dyn Fn(u32, u32) -> (u8, u8, u8)) {
        let row = (w * 3).div_ceil(4) * 4;
        let size = 54 + row * h;
        let mut b = Vec::new();
        b.extend(b"BM");
        b.extend(size.to_le_bytes());
        b.extend([0u8; 4]);
        b.extend(54u32.to_le_bytes());
        b.extend(40u32.to_le_bytes());
        b.extend((w as i32).to_le_bytes());
        b.extend((h as i32).to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(24u16.to_le_bytes());
        b.extend([0u8; 24]);
        for y in (0..h).rev() {
            for x in 0..w {
                let (r, g, bl) = at(x, y);
                b.extend([bl, g, r]);
            }
            b.extend(vec![0u8; (row - w * 3) as usize]);
        }
        std::fs::write(path, b).unwrap();
    }

    #[test]
    fn a_picture_file_is_read() {
        let path = std::env::temp_dir().join(format!("pixel-pet-photo-test-{}.bmp", std::process::id()));
        bmp(&path, 400, 400, &photo);
        let made = from_file(&path, PAL);
        let _ = std::fs::remove_file(&path);
        let (head, body) = made.expect("it opens");
        assert!(b"OozyCDse".contains(&head[8][8]), "the face is orange, got {}", head[8][8] as char);
        assert!(b"iWGw".contains(&body));
        let missing = from_file(std::path::Path::new("no such picture.png"), PAL);
        assert!(missing.is_err());
    }

    #[test]
    fn tall_wide_and_tiny_pictures_all_fit() {
        for (w, h) in [(40, 400), (900, 120), (9, 9)] {
            let (head, _) = parts(w, h, &|_, _| (10, 200, 30), PAL, false);
            assert_eq!((head.len(), head[0].len()), (H, W));
            assert!(!head.iter().flatten().any(|c| *c == b'E'));
        }
    }
}
