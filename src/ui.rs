use alloc::{vec, vec::Vec};
use core::convert::Infallible;
use embedded_graphics::{
    mono_font::{ascii::FONT_10X20, MonoTextStyle},
    pixelcolor::Rgb888 as Color,
    prelude::*,
    primitives::{Circle, PrimitiveStyle, Rectangle, RoundedRectangle},
    text::{Alignment, Text},
};

mod twilight;
pub const PRESETS: [(&str, &str); 6] = [
    ("Eclipse", include_str!("../themes/eclipse.theme")),
    ("Tide", include_str!("../themes/tide.theme")),
    ("Signal", include_str!("../themes/signal.theme")),
    ("Summit", include_str!("../themes/summit.theme")),
    ("Ember", include_str!("../themes/ember.theme")),
    ("Vesper", include_str!("../themes/vesper.theme")),
];
pub const ITEMS: [&str; 3] = ["Windows", "Linux", "Firmware"];
#[derive(Clone, Copy)]
enum Layout {
    Twilight,
    Matrix,
    Ridge,
    Cards,
    List,
    Dock,
}
#[derive(Clone, Copy)]
pub struct Theme {
    layout: Layout,
    top: Color,
    bottom: Color,
    accent: Color,
}
pub fn parse(s: &str) -> Option<Theme> {
    let mut words = s.split_ascii_whitespace();
    let layout = match words.next()? {
        "cards" => Layout::Cards,
        "list" => Layout::List,
        "matrix" => Layout::Matrix,
        "ridge" => Layout::Ridge,
        "dock" => Layout::Dock,
        "twilight" => Layout::Twilight,
        _ => return None,
    };
    let mut color = || {
        let v = words.next()?;
        if v.len() != 6 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let n = u32::from_str_radix(v, 16).ok()?;
        Some(Color::new((n >> 16) as u8, (n >> 8) as u8, n as u8))
    };
    let theme = Theme {
        layout,
        top: color()?,
        bottom: color()?,
        accent: color()?,
    };
    words.next().is_none().then_some(theme)
}
pub struct Screen {
    pub pixels: Vec<Color>,
    size: Size,
}
impl OriginDimensions for Screen {
    fn size(&self) -> Size {
        self.size
    }
}
impl DrawTarget for Screen {
    type Color = Color;
    type Error = Infallible;
    fn draw_iter<I: IntoIterator<Item = Pixel<Color>>>(&mut self, it: I) -> Result<(), Infallible> {
        for Pixel(p, c) in it {
            if (p.x as u32) < self.size.width && (p.y as u32) < self.size.height {
                self.pixels[p.y as usize * self.size.width as usize + p.x as usize] = c;
            }
        }
        Ok(())
    }
}
fn mix(a: Color, b: Color, t: u32) -> Color {
    let blend = |x: u8, y: u8| ((x as u32 * (256 - t) + y as u32 * t) / 256) as u8;
    Color::new(
        blend(a.r(), b.r()),
        blend(a.g(), b.g()),
        blend(a.b(), b.b()),
    )
}
impl Screen {
    fn label(&mut self, x: i32, y: i32, s: &str, c: Color) {
        Text::with_alignment(
            s,
            Point::new(x, y),
            MonoTextStyle::new(&FONT_10X20, c),
            Alignment::Center,
        )
        .draw(self)
        .unwrap();
    }
    fn dot(&mut self, x: i32, y: i32, r: u32, c: Color) {
        Circle::with_center(Point::new(x, y), 2 * r)
            .into_styled(PrimitiveStyle::with_fill(c))
            .draw(self)
            .unwrap();
    }
    fn panel(&mut self, x: i32, y: i32, w: u32, h: u32, c: Color) {
        RoundedRectangle::with_equal_corners(
            Rectangle::with_center(Point::new(x, y), Size::new(w, h)),
            if w < 20 {
                Size::new(1, 1)
            } else {
                Size::new(16, 16)
            },
        )
        .into_styled(PrimitiveStyle::with_fill(c))
        .draw(self)
        .unwrap();
    }
    pub fn render(
        w: u32,
        h: u32,
        t: Theme,
        name: &str,
        sel: usize,
        status: &str,
        clock: &str,
    ) -> Self {
        let mut s = Self {
            size: Size::new(w, h),
            pixels: vec![Color::BLACK; (w * h) as usize],
        };
        let (x, y) = (w as i32 / 2, h as i32 / 2);
        let a = t.accent;
        if matches!(t.layout, Layout::Twilight) {
            s.twilight(t, name, sel, status, clock);
            return s;
        }
        for (i, row) in s.pixels.chunks_mut(w as usize).enumerate() {
            let bg = mix(t.top, t.bottom, i as u32 * 256 / h);
            row.fill(bg);
            for (j, p) in row.iter_mut().enumerate() {
                let d = (j as i32 - x).pow(2) + (i as i32 - y + 155).pow(2);
                if d < 90000 {
                    *p = mix(bg, a, ((90000 - d) / 1300) as u32);
                }
            }
        }
        let matrix = matches!(t.layout, Layout::Matrix);
        if matrix {
            let mut glyphs = Self {
                size: Size::new(84, 24),
                pixels: vec![Color::BLACK; 84 * 24],
            };
            glyphs.label(42, 18, "LUMABOOT", Color::WHITE);
            for (idx, c) in glyphs.pixels.iter().enumerate() {
                let px = x + (idx % 84) as i32 * 5 - 210;
                let py = y - 145 + (idx / 84) as i32 * 5;
                s.dot(
                    px,
                    py,
                    2,
                    if *c == Color::WHITE {
                        Color::WHITE
                    } else {
                        Color::new(38, 38, 38)
                    },
                );
            }
            s.dot(x + 222, y - 60, 7, a);
        } else {
            let mut seed = 42u32;
            for _ in 0..125 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let i = seed as usize % s.pixels.len();
                s.pixels[i] = mix(s.pixels[i], Color::WHITE, 80 + seed % 130);
            }
            // Cut the crescent directly into the sky so the gradient shows through.
            for dy in -34i32..=34 {
                for dx in -34i32..=34 {
                    if dx * dx + dy * dy <= 34 * 34 && (dx - 13).pow(2) + (dy + 10).pow(2) > 30 * 30
                    {
                        s.pixels[((y - 161 + dy) * w as i32 + x + dx) as usize] = a;
                    }
                }
            }
            if matches!(t.layout, Layout::Ridge) {
                s.dot(x, y - 135, 58, a);
                // Layer triangular waves to build a mountain silhouette at any resolution.
                for layer in 0..3 {
                    for j in 0..w as i32 {
                        let u = j + layer * 175;
                        let wave = |period: i32| (u % period - period / 2).abs();
                        let start =
                            y - 160 + layer * 52 + wave(353) / 2 + wave(117) / 3 + wave(41) / 4;
                        let color = mix(t.bottom, t.top, 140 + layer as u32 * 54);
                        for row in start..h as i32 {
                            s.pixels[(row * w as i32 + j) as usize] = color;
                        }
                    }
                }
                s.label(x, y - 24, "L U M A B O O T", Color::WHITE);
            } else {
                s.label(x, y - 95, "L U M A B O O T", Color::WHITE);
            }
        }
        let dark = Color::new(15, 18, 33);
        for (i, title) in ITEMS.iter().enumerate() {
            let k = i as i32 - 1;
            let (cx, cy, width, height) = match t.layout {
                Layout::Twilight => unreachable!(),
                Layout::Matrix => (x + k * 166, y + 40, 148, 104),
                Layout::Ridge => (x + k * 184, y + 57, 172, 64),
                Layout::Cards => (x + k * 174, y + 22, 158, 144),
                Layout::List => (x, y + 28 + k * 56, 380, 48),
                Layout::Dock => (x + k * 108, y + 4, 88, 84),
            };
            let active = i == sel;
            let ink = if active { dark } else { Color::WHITE };
            let fill = if matrix {
                if active {
                    Color::WHITE
                } else {
                    Color::new(40, 40, 40)
                }
            } else if active {
                a
            } else {
                mix(dark, t.bottom, 60)
            };
            s.panel(cx, cy, width, height, fill);
            let (ix, iy) = match t.layout {
                Layout::Twilight => unreachable!(),
                Layout::Ridge => (cx - 55, cy),
                Layout::Matrix | Layout::Cards => (cx, cy - 16),
                Layout::List => (cx - 150, cy),
                Layout::Dock => (cx, cy),
            };
            match i {
                0 => {
                    for dx in [-8, 8] {
                        for dy in [-8, 8] {
                            s.panel(ix + dx, iy + dy, 14, 14, ink);
                        }
                    }
                }
                1 => {
                    s.dot(ix, iy, 17, ink);
                    s.dot(ix, iy + 3, 12, fill);
                    s.dot(ix - 5, iy - 3, 2, ink);
                    s.dot(ix + 5, iy - 3, 2, ink);
                    s.panel(ix, iy + 3, 8, 4, ink);
                }
                _ => {
                    s.dot(ix, iy, 16, ink);
                    s.dot(ix, iy, 12, fill);
                    s.dot(ix, iy, 6, ink);
                }
            }
            match t.layout {
                Layout::Twilight => unreachable!(),
                Layout::Matrix => {
                    s.label(cx, cy + 31, title, ink);
                    if active {
                        s.dot(cx + 54, cy - 34, 6, a);
                    }
                }
                Layout::Ridge => s.label(cx + 21, cy + 6, title, ink),
                Layout::Cards => s.label(cx, cy + 39, title, ink),
                Layout::List => {
                    s.label(cx, cy + 6, title, ink);
                    if active {
                        s.label(cx + 150, cy + 6, ">", ink)
                    }
                }
                Layout::Dock => {
                    if active {
                        s.label(x, y + 82, title, Color::WHITE)
                    }
                }
            }
        }
        s.label(x, y + 151, status, Color::WHITE);
        s.label(x, y + 198, "Arrows  Move     T  Theme     Esc  Exit", a);
        s.label(x, 35, name, a);
        s
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed() {
        for s in [
            "",
            "dock ffffff 000000",
            "cards 000000 +12345 ffffff",
            "list 000000 111111 222222 extra",
        ] {
            assert!(parse(s).is_none())
        }
    }
    #[test]
    fn presets() {
        for (name, data) in PRESETS {
            let t = parse(data).unwrap();
            let draw = |i| Screen::render(640, 480, t, name, i, "", "--:--").pixels;
            assert_ne!(draw(0), draw(1));
        }
    }
}
