#![cfg_attr(target_os = "uefi", no_std)]
#![cfg_attr(target_os = "uefi", no_main)]
extern crate alloc;
use embedded_graphics::prelude::RgbColor;
mod ui;
use ui::*;
#[cfg(target_os = "uefi")]
mod loader;
#[cfg(not(target_os = "uefi"))]
const PROMPT: &str = "Example entries";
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
        &ITEMS,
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
                pointer::Pointer,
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
        let mut message = alloc::string::String::new();
        loop {
            let entries = loader::discover();
            let count = entries.len();
            let mut details = false;
            sel = sel.min(count.saturating_sub(1));
            let labels: alloc::vec::Vec<_> = entries.iter().map(|e| e.label.as_str()).collect();

            let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
            let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
            let (w, h) = gop.current_mode_info().resolution();
            if !(640..=4096).contains(&w) || !(480..=2160).contains(&h) {
                return Err(Status::UNSUPPORTED.into());
            }
            let devices = boot::find_handles::<Pointer>().unwrap_or_default();
            let mut mouse = devices
                .iter()
                .rev()
                .find_map(|h| boot::open_protocol_exclusive::<Pointer>(*h).ok());
            if let Some(p) = mouse.as_mut() {
                let _ = p.reset(false);
            }
            let mut cursor = Cursor {
                x: w as i32 / 2,
                y: h as i32 / 2,
                down: false,
            };
            let mut visible = false;
            loop {
                let page = sel / 3 * 3;
                let items = &labels[page..count.min(page + 3)];
                let (name, t) = if let Some(&(name, data)) = PRESETS.get(theme) {
                    (name, parse(data).unwrap())
                } else {
                    ("Custom", custom.unwrap())
                };
                {
                    let time = uefi::runtime::get_time()
                        .ok()
                        .map(|v| alloc::format!("{:02}:{:02}", v.hour(), v.minute()));
                    let status = if !message.is_empty() {
                        message.clone()
                    } else if let Some(e) = entries.get(sel) {
                        if details {
                            alloc::format!("{:.60}", e.detail)
                        } else if count > 1 {
                            alloc::format!(
                                "{} of {}   /   Volume {}",
                                sel + 1,
                                count,
                                e.volume_number
                            )
                        } else {
                            alloc::format!("Volume {}", e.volume_number)
                        }
                    } else {
                        alloc::string::String::new()
                    };
                    let screen = Screen::render(
                        w as u32,
                        h as u32,
                        t,
                        name,
                        items,
                        sel - page,
                        &status,
                        time.as_deref().unwrap_or("--:--"),
                    );
                    let mut buffer: alloc::vec::Vec<_> = screen
                        .pixels
                        .iter()
                        .map(|p| BltPixel::new(p.r(), p.g(), p.b()))
                        .collect();
                    if visible {
                        for dy in 0..16 {
                            for dx in 0..=dy / 2 {
                                let (x, y) = (cursor.x as usize + dx, cursor.y as usize + dy);
                                if x < w && y < h {
                                    let c = if dx == 0 || dx == dy / 2 || dy == 15 {
                                        0
                                    } else {
                                        255
                                    };
                                    buffer[y * w + x] = BltPixel::new(c, c, c);
                                }
                            }
                        }
                    }
                    gop.blt(BltOp::BufferToVideo {
                        buffer: &buffer,
                        src: BltRegion::Full,
                        dest: (0, 0),
                        dims: (w, h),
                    })?;
                }
                enum Input {
                    Key(Key),
                    Mouse(uefi::proto::console::pointer::PointerState),
                }
                let event = loop {
                    let key = uefi::system::with_stdin(|input| input.wait_for_key_event()).unwrap();
                    if let Some(pointer) = mouse.as_mut() {
                        if let Some(move_event) = pointer.wait_for_input_event() {
                            match boot::wait_for_event(&mut [key, move_event]) {
                                Ok(0) => {}
                                Ok(_) => {
                                    match pointer.read_state() {
                                        Ok(Some(state)) => break Input::Mouse(state),
                                        Ok(None) => {}
                                        Err(_) => mouse = None,
                                    }
                                    continue;
                                }
                                Err(_) => {
                                    mouse = None;
                                    continue;
                                }
                            }
                        } else {
                            mouse = None;
                            continue;
                        }
                    } else {
                        boot::wait_for_event(&mut [key])
                            .map_err(|e| uefi::Error::new(e.status(), ()))?;
                    }
                    if let Some(k) = uefi::system::with_stdin(|input| input.read_key())? {
                        break Input::Key(k);
                    }
                };
                let key = match event {
                    Input::Key(k) => {
                        visible = false;
                        k
                    }
                    Input::Mouse(state) => {
                        let [dx, dy, _] = state.relative_movement;
                        visible = true;
                        let Some((entry, click)) = cursor.update(
                            t,
                            items,
                            (w as i32, h as i32),
                            (dx, dy),
                            state.button[0],
                        ) else {
                            continue;
                        };
                        let entry = sel / 3 * 3 + entry;
                        if entry >= count {
                            continue;
                        }
                        if sel != entry {
                            message.clear();
                            sel = entry;
                        }
                        if !click {
                            continue;
                        }
                        Key::Printable(uefi::Char16::try_from('\r').unwrap())
                    }
                };
                message.clear();
                match key {
                    Key::Special(ScanCode::ESCAPE) => return Ok(()),
                    _ if count == 0 => continue,
                    Key::Special(ScanCode::LEFT | ScanCode::UP) => sel = (sel + count - 1) % count,
                    Key::Special(ScanCode::RIGHT | ScanCode::DOWN) => sel = (sel + 1) % count,
                    Key::Printable(c) => match char::from(c) {
                        'd' | 'D' => details = !details,
                        't' | 'T' => {
                            theme = (theme + 1) % (PRESETS.len() + usize::from(custom.is_some()))
                        }
                        '\r' => {
                            let Some(entry) = entries.get(sel) else {
                                return Ok(());
                            };
                            drop(mouse);
                            drop(gop);
                            message = match entry.start() {
                                Ok(()) => "Loader returned to LumaBoot".into(),
                                Err(err) if err.status() == Status::ABORTED => {
                                    "Startup cancelled. Press Esc to go back.".into()
                                }
                                Err(err) => {
                                    alloc::format!("Could not start loader ({:?})", err.status())
                                }
                            };
                            break;
                        }
                        _ => continue,
                    },
                    _ => continue,
                }
            }
        }
    }
}

#[cfg(any(test, target_os = "uefi"))]
struct Cursor {
    x: i32,
    y: i32,
    down: bool,
}
#[cfg(any(test, target_os = "uefi"))]
impl Cursor {
    fn update(
        &mut self,
        t: Theme,
        items: &[&str],
        (w, h): (i32, i32),
        (dx, dy): (i32, i32),
        down: bool,
    ) -> Option<(usize, bool)> {
        self.x = self.x.saturating_add(dx).clamp(0, w - 1);
        self.y = self.y.saturating_add(dy).clamp(0, h - 1);
        let click = down && !self.down;
        self.down = down;
        t.hit(w, h, items, self.x, self.y)
            .map(|entry| (entry, click))
    }
}
#[test]
fn mouse_hover_click_drag_and_edges() {
    let mut cursor = Cursor {
        x: 400,
        y: 481,
        down: false,
    };
    let t = parse(PRESETS[0].1).unwrap();
    let mut step = |dx, down| cursor.update(t, &ITEMS, (800, 600), (dx, 0), down);
    assert_eq!(step(0, false), Some((1, false)));
    assert_eq!(step(120, true), Some((2, true)));
    assert_eq!(step(-120, true), Some((1, false)));
    assert_eq!(step(i32::MAX, false), None);
    assert_eq!(cursor.x, 799);
}
