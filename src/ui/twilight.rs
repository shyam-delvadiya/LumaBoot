use super::*;

// Interpolate deterministic samples at several scales for the distant ridges.
fn noise(x: i32, scale: i32) -> i32 {
    let sample = |v: i32| {
        let n = (v as u32).wrapping_mul(0x9e3779b9);
        ((n ^ n.rotate_left(13)) % 256) as i32
    };
    let (q, r) = (x.div_euclid(scale), x.rem_euclid(scale));
    (sample(q) * (scale - r) + sample(q + 1) * r) / 256
}

impl Screen {
    pub(super) fn twilight(
        &mut self,
        t: Theme,
        name: &str,
        items: &[&str],
        sel: usize,
        status: &str,
        clock: &str,
    ) {
        let (w, h) = (self.size.width as i32, self.size.height as i32);
        let (x, y) = (w / 2, h / 2);
        let night = Color::new(8, 16, 34);
        let ice = Color::new(206, 231, 255);
        let radius = h.min(w) / 6;
        for (i, row) in self.pixels.chunks_mut(w as usize).enumerate() {
            row.fill(mix(t.top, t.bottom, (i as u32 * 310 / h as u32).min(256)));
        }
        self.dot(x, y - h / 7, radius as u32, t.accent);
        for j in 0..w {
            let dx = (j - x).abs();
            let rough = |k| noise(k, 66) / 3 + noise(k, 21) / 2 + noise(k, 7);
            let cloud = y + h / 10 + (dx - w / 3).abs() / 3 - rough(j);
            let ridge = y + dx / 3 + rough(j + 200) - 20;
            let near = y + h / 6 + rough(j + 700) - dx / 5;
            for i in cloud.min(ridge).min(near)..h {
                let p = &mut self.pixels[(i * w + j) as usize];
                if i >= cloud {
                    let glow = mix(t.bottom, t.accent, 90);
                    *p = mix(glow, night, ((i - cloud) * 3).min(236) as u32);
                }
                if i >= ridge {
                    *p = mix(night, t.top, if j < x { 140 } else { 40 });
                }
                if i >= near {
                    *p = mix(night, t.top, 26);
                }
            }
        }
        // A dark top bar and launcher keep labels legible across custom palettes.
        self.panel(x, 9, 560, 46, night);
        self.label(x - 198, 20, "LumaBoot", ice);
        self.label(x, 20, name, ice);
        self.label(x + 188, 20, "UEFI", ice);
        self.dot(x + 228, 14, 4, t.accent);
        let mut digits = Self {
            size: Size::new(54, 24),
            pixels: vec![Color::BLACK; 54 * 24],
        };
        digits.label(27, 17, clock, ice);
        let scale = (h.min(w) / 180).clamp(2, 6);
        for (i, p) in digits.pixels.iter().enumerate() {
            if *p == ice {
                self.panel(
                    x + radius + (i as i32 % 54) * scale,
                    y - h / 7 - radius + (i as i32 / 54) * scale,
                    scale as u32,
                    scale as u32,
                    ice,
                );
            }
        }
        let base = h - 119;
        self.panel(x, base, 520, 72, night);
        for (i, title) in items.iter().enumerate() {
            let (cx, base, bw, bh) = t.bounds(w, h, i);
            if i == sel {
                self.panel(cx, base, bw, bh, ice);
                self.dot(cx - 72, base, 5, t.accent);
            }
            self.label(cx, base + 6, title, if i == sel { night } else { ice });
        }
        self.label(x, h - 54, status, ice);
        self.label(x, h - 21, "Arrows  Move    Enter  Select    Esc  Exit", ice);
    }
}
