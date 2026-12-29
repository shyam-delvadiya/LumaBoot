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
pub const PRESETS: [(&str, &str); 1] = [("Vesper", include_str!("../themes/vesper.theme"))];
#[cfg(not(target_os = "uefi"))]
pub const ITEMS: [&str; 3] = ["Windows", "Ubuntu", "Fedora"];
#[derive(Clone, Copy)]
pub struct Theme {
    top: Color,
    bottom: Color,
    accent: Color,
}
pub fn parse(s: &str) -> Option<Theme> {
    let mut words = s.split_ascii_whitespace();
    if words.next()? != "twilight" {
        return None;
    }
    let mut color = || {
        let v = words.next()?;
        if v.len() != 6 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let n = u32::from_str_radix(v, 16).ok()?;
        Some(Color::new((n >> 16) as u8, (n >> 8) as u8, n as u8))
    };
    let theme = Theme {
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
        items: &[&str],
        sel: usize,
        status: &str,
        clock: &str,
    ) -> Self {
        let mut s = Self {
            size: Size::new(w, h),
            pixels: vec![Color::BLACK; (w * h) as usize],
        };
        s.twilight(t, name, items, sel, status, clock);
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
            "twilight ffffff 000000",
            "twilight 000000 +12345 ffffff",
            "twilight 000000 111111 222222 extra",
        ] {
            assert!(parse(s).is_none())
        }
    }
    #[test]
    fn presets() {
        for (name, data) in PRESETS {
            let t = parse(data).unwrap();
            let draw = |i| Screen::render(640, 480, t, name, &ITEMS, i, "", "--:--").pixels;
            assert_ne!(draw(0), draw(1));
        }
    }
}

impl Theme {
    fn bounds(self, w: i32, h: i32, items: &[&str], i: usize) -> (i32, i32, u32, u32) {
        let width = |title: &&str| (title.len() as i32 * 10 + 44).clamp(108, 168);
        let total = items.iter().map(width).sum::<i32>() + 10 * (items.len() as i32 - 1);
        let left = (w - total) / 2 + items[..i].iter().map(width).sum::<i32>() + 10 * i as i32;
        let button = width(&items[i]);
        (left + button / 2, h - 119, button as u32, 48)
    }
    #[cfg(any(test, target_os = "uefi"))]
    pub fn hit(self, w: i32, h: i32, items: &[&str], px: i32, py: i32) -> Option<usize> {
        (0..items.len()).find(|&i| {
            let (cx, cy, width, height) = self.bounds(w, h, items, i);
            Rectangle::with_center(Point::new(cx, cy), Size::new(width, height))
                .contains(Point::new(px, py))
        })
    }
}
#[test]
fn hit_regions() {
    for (_, data) in PRESETS {
        let t = parse(data).unwrap();
        for n in 0..=3 {
            let items = &ITEMS[..n];
            for i in 0..n {
                let (x, y, _, _) = t.bounds(801, 601, items, i);
                assert_eq!(t.hit(801, 601, items, x, y), Some(i));
            }
            assert_eq!(t.hit(801, 601, items, 0, 0), None);
        }
    }
}
