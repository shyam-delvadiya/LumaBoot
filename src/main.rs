#![cfg_attr(target_os = "uefi", no_std)]
#![cfg_attr(target_os = "uefi", no_main)]
extern crate alloc;
use embedded_graphics::prelude::RgbColor;
mod ui;
use ui::*;
const PROMPT: &str = "Demo entries  /  Enter to inspect";
#[cfg(not(target_os = "uefi"))]
fn main() {
    use std::io::Write;
    let args: Vec<_> = std::env::args().collect();
    let data = match args.get(1) {
        Some(path) => std::fs::read_to_string(path).expect("theme file"),
        None => PRESETS[0].1.into(),
    };
    let name = PRESETS
        .iter()
        .find(|(_, s)| *s == data)
        .map_or("Custom", |p| p.0);
    let selected = args.get(2).map_or(0, |s| s.parse().expect("entry index"));
    assert!(selected < ITEMS.len());
    let screen = Screen::render(
        800,
        600,
        parse(&data).expect("invalid theme"),
        name,
        selected,
        PROMPT,
        "12:37",
    );
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    out.write_all(b"P6\n800 600\n255\n").unwrap();
    for p in screen.pixels {
        out.write_all(&[p.r(), p.g(), p.b()]).unwrap();
    }
    out.flush().unwrap();
}
#[cfg(target_os = "uefi")]
mod firmware {
    use super::*;
    use uefi::{
        prelude::*,
        proto::{
            console::{
                gop::{BltOp, BltPixel, BltRegion, GraphicsOutput},
                text::{Key, ScanCode},
            },
            media::file::{File, FileAttribute, FileMode},
        },
    };
    fn custom() -> Option<Theme> {
        let mut fs = boot::get_image_file_system(boot::image_handle()).ok()?;
        let mut root = fs.open_volume().ok()?;
        let mut file = root
            .open(
                cstr16!(r"\EFI\LumaBoot\theme.txt"),
                FileMode::Read,
                FileAttribute::empty(),
            )
            .ok()?
            .into_regular_file()?;
        let mut bytes = [0; 257];
        let n = file.read(&mut bytes).ok()?;
        if n > 256 {
            return None;
        }
        parse(core::str::from_utf8(&bytes[..n]).ok()?)
    }
    #[entry]
    fn main() -> Status {
        match run() {
            Ok(()) => Status::SUCCESS,
            Err(e) => e.status(),
        }
    }
    fn run() -> uefi::Result {
        uefi::helpers::init()?;
        let custom = custom();
        let mut theme = if custom.is_some() { PRESETS.len() } else { 0 };
        let mut sel = 0;
        let mut status = PROMPT;
        let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
        let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
        let (w, h) = gop.current_mode_info().resolution();
        if !(640..=4096).contains(&w) || !(480..=2160).contains(&h) {
            return Err(Status::UNSUPPORTED.into());
        }
        loop {
            let (name, t) = if let Some(&(name, data)) = PRESETS.get(theme) {
                (name, parse(data).unwrap())
            } else {
                ("Custom", custom.unwrap())
            };
            {
                let time = uefi::runtime::get_time()
                    .ok()
                    .map(|v| alloc::format!("{:02}:{:02}", v.hour(), v.minute()));
                let screen = Screen::render(
                    w as u32,
                    h as u32,
                    t,
                    name,
                    sel,
                    status,
                    time.as_deref().unwrap_or("--:--"),
                );
                let buffer: alloc::vec::Vec<_> = screen
                    .pixels
                    .iter()
                    .map(|p| BltPixel::new(p.r(), p.g(), p.b()))
                    .collect();
                gop.blt(BltOp::BufferToVideo {
                    buffer: &buffer,
                    src: BltRegion::Full,
                    dest: (0, 0),
                    dims: (w, h),
                })?;
            }
            let key = uefi::system::with_stdin(|input| -> uefi::Result<Key> {
                loop {
                    let mut events = [input.wait_for_key_event().unwrap()];
                    boot::wait_for_event(&mut events)
                        .map_err(|e| uefi::Error::new(e.status(), ()))?;
                    if let Some(k) = input.read_key()? {
                        return Ok(k);
                    }
                }
            })?;
            status = PROMPT;
            match key {
                Key::Special(ScanCode::ESCAPE) => return Ok(()),
                Key::Special(ScanCode::LEFT | ScanCode::UP) => {
                    sel = (sel + ITEMS.len() - 1) % ITEMS.len()
                }
                Key::Special(ScanCode::RIGHT | ScanCode::DOWN) => sel = (sel + 1) % ITEMS.len(),
                Key::Printable(c) => match char::from(c) {
                    't' | 'T' => {
                        theme = (theme + 1) % (PRESETS.len() + usize::from(custom.is_some()))
                    }
                    '\r' => {
                        status = [
                            "Windows Boot Manager  /  Preview only",
                            "Linux EFI loader  /  Preview only",
                            "UEFI settings  /  Preview only",
                        ][sel]
                    }
                    _ => continue,
                },
                _ => continue,
            }
        }
    }
}
