use arboard::{Clipboard, ImageData};
use image::{Rgba, RgbaImage};
use std::error::Error;

const LIGHT: [u8; 4] = [240, 217, 181, 255];
const DARK: [u8; 4] = [181, 136, 99, 255];

fn piece_bytes(ch: char) -> &'static [u8] {
    match ch {
        'P' => include_bytes!("../assets/pieces/wP.png"),
        'R' => include_bytes!("../assets/pieces/wR.png"),
        'N' => include_bytes!("../assets/pieces/wN.png"),
        'B' => include_bytes!("../assets/pieces/wB.png"),
        'Q' => include_bytes!("../assets/pieces/wQ.png"),
        'K' => include_bytes!("../assets/pieces/wK.png"),
        'p' => include_bytes!("../assets/pieces/bP.png"),
        'r' => include_bytes!("../assets/pieces/bR.png"),
        'n' => include_bytes!("../assets/pieces/bN.png"),
        'b' => include_bytes!("../assets/pieces/bB.png"),
        'q' => include_bytes!("../assets/pieces/bQ.png"),
        'k' => include_bytes!("../assets/pieces/bK.png"),
        _ => &[],
    }
}

fn parse_fen(fen: &str) -> Vec<Vec<char>> {
    let placement = fen.trim().split_whitespace().next().unwrap_or("");
    let mut board = Vec::new();
    for rank in placement.split('/') {
        let mut row = Vec::new();
        for ch in rank.chars() {
            if let Some(n) = ch.to_digit(10) {
                for _ in 0..n { row.push('.'); }
            } else {
                row.push(ch);
            }
        }
        board.push(row);
    }
    board
}

fn get_piece_image(ch: char, cell: u32) -> RgbaImage {
    let bytes = piece_bytes(ch);
    if bytes.is_empty() {
        return RgbaImage::new(cell, cell);
    }
    let img = image::load_from_memory(bytes).expect("Invalid piece PNG").to_rgba8();
    if img.width() == cell && img.height() == cell {
        img
    } else {
        image::imageops::resize(&img, cell, cell, image::imageops::FilterType::Lanczos3)
    }
}

fn blend_overlay(dst: &mut RgbaImage, src: &RgbaImage, x: i64, y: i64) {
    for sy in 0..src.height() {
        for sx in 0..src.width() {
            let dx = x + sx as i64;
            let dy = y + sy as i64;
            if dx < 0 || dy < 0 || dx >= dst.width() as i64 || dy >= dst.height() as i64 {
                continue;
            }
            let sp = *src.get_pixel(sx, sy);
            if sp[3] == 0 { continue; }
            let dp = dst.get_pixel_mut(dx as u32, dy as u32);
            let sa = sp[3] as f32 / 255.0;
            let da = 1.0 - sa;
            for i in 0..4 {
                dp[i] = ((sp[i] as f32 * sa) + (dp[i] as f32 * da)) as u8;
            }
        }
    }
}

fn generate_board(fen: &str, size: u32, flip: bool) -> RgbaImage {
    let cell = size / 8;
    let mut img = RgbaImage::from_pixel(size, size, Rgba([0, 0, 0, 0]));

    for row in 0..8 {
        for col in 0..8 {
            let color = if (row + col) % 2 == 0 { LIGHT } else { DARK };
            for dy in 0..cell {
                for dx in 0..cell {
                    img.put_pixel(col * cell + dx, row * cell + dy, Rgba(color));
                }
            }
        }
    }

    let board = parse_fen(fen);

    for row in 0..8 {
        for col in 0..8 {
            let (br, bc) = if flip {
                (7 - row, 7 - col)
            } else {
                (row, col)
            };
            let piece = board[br as usize][bc as usize];
            if piece == '.' { continue; }

            let piece_img = get_piece_image(piece, cell);
            let x = (col * cell) as i64;
            let y = (row * cell) as i64;
            blend_overlay(&mut img, &piece_img, x, y);
        }
    }

    img
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    use std::io::Write;
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("/tmp/fen-to-image.log")
        .unwrap();

    let _ = writeln!(log, "--- {:?} ---", std::time::SystemTime::now());
    let _ = writeln!(log, "args: {:?}", args);
    let _ = writeln!(log, "WAYLAND_DISPLAY={:?}", std::env::var("WAYLAND_DISPLAY"));
    let _ = writeln!(log, "DISPLAY={:?}", std::env::var("DISPLAY"));
    let _ = writeln!(log, "XAUTHORITY={:?}", std::env::var("XAUTHORITY"));

    if args.len() < 2 {
        let _ = writeln!(log, "ERROR: not enough args");
        eprintln!("Usage: {} <FEN> [size]", args[0]);
        std::process::exit(1);
    }

    let mut fen = args[1].clone();
    let mut flip = false;
    if fen.starts_with("fen://") {
        fen = fen.strip_prefix("fen://").unwrap().to_string();
        if let Some(pos) = fen.find("?flip=1") {
            flip = true;
            fen = fen[..pos].to_string();
            let _ = writeln!(log, "flip=1 detected");
        }
        match urlencoding::decode(&fen) {
            Ok(decoded) => fen = decoded.into_owned(),
            Err(e) => {
                let _ = writeln!(log, "ERROR: decode failed: {}", e);
                std::process::exit(1);
            }
        }
    }
    let size = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(256u32);
    let _ = writeln!(log, "fen={} flip={} size={}", fen, flip, size);

    let img = generate_board(&fen, size, flip);
    let (w, h) = img.dimensions();

    let raw_bytes: Vec<u8> = img.as_raw().to_vec();

    let result: Result<(), Box<dyn Error>> = (|| {
        if std::env::var("WAYLAND_DISPLAY").is_ok() {
            let mut png_data: Vec<u8> = Vec::new();
            img.write_to(&mut std::io::Cursor::new(&mut png_data), image::ImageFormat::Png)?;

            let mut opts = wl_clipboard_rs::copy::Options::new();
            opts.foreground(true);
            opts.clipboard(wl_clipboard_rs::copy::ClipboardType::Regular);
            opts.serve_requests(wl_clipboard_rs::copy::ServeRequests::Only(1));

            let sources = vec![wl_clipboard_rs::copy::MimeSource {
                source: wl_clipboard_rs::copy::Source::Bytes(png_data.into_boxed_slice()),
                mime_type: wl_clipboard_rs::copy::MimeType::Specific("image/png".to_string()),
            }];

            let _ = writeln!(log, "Using Wayland clipboard (wl-clipboard-rs)");
            opts.copy_multi(sources)?;
        } else {
            let _ = writeln!(log, "Using X11 clipboard (arboard)");
            let mut clipboard = Clipboard::new()?;
            clipboard.set_image(ImageData {
                width: w as usize,
                height: h as usize,
                bytes: raw_bytes.into(),
            })?;
        }
        Ok(())
    })();

    match result {
        Ok(()) => {
            let _ = writeln!(log, "SUCCESS: board {}x{} copied", size, size);
            println!("Chess board {}x{} copied to clipboard!", size, size);
        }
        Err(e) => {
            let _ = writeln!(log, "ERROR: {}", e);
            eprintln!("Clipboard error: {}", e);
            std::process::exit(1);
        }
    }
}