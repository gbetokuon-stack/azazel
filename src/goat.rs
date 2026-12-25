use ratatui::style::Color;
use std::f64::consts::PI;

/// A high-resolution Unicode Braille canvas (2 columns × 4 rows of dots per terminal cell).
pub struct BrailleCanvas {
    pub cell_w: usize,
    pub cell_h: usize,
    bits: Vec<u8>,
    intensity: Vec<f64>,
    glow_tag: Vec<bool>, // Marks demonic eyes / third-eye rune / crown sigil for ember pulse
}

impl BrailleCanvas {
    pub fn new(cell_w: usize, cell_h: usize) -> Self {
        let len = cell_w * cell_h;
        Self {
            cell_w,
            cell_h,
            bits: vec![0u8; len],
            intensity: vec![0.0f64; len],
            glow_tag: vec![false; len],
        }
    }

    pub fn dot_w(&self) -> usize {
        self.cell_w * 2
    }

    pub fn dot_h(&self) -> usize {
        self.cell_h * 4
    }

    pub fn set_dot(&mut self, x: i32, y: i32, val: f64, is_glow: bool) {
        if x < 0 || y < 0 {
            return;
        }
        let ux = x as usize;
        let uy = y as usize;
        if ux >= self.dot_w() || uy >= self.dot_h() {
            return;
        }
        let cx = ux / 2;
        let cy = uy / 4;
        let dx = ux % 2;
        let dy = uy % 4;
        let bit = match (dx, dy) {
            (0, 0) => 0x01,
            (0, 1) => 0x02,
            (0, 2) => 0x04,
            (1, 0) => 0x08,
            (1, 1) => 0x10,
            (1, 2) => 0x20,
            (0, 3) => 0x40,
            (1, 3) => 0x80,
            _ => 0,
        };
        let idx = cy * self.cell_w + cx;
        self.bits[idx] |= bit;
        if val > self.intensity[idx] {
            self.intensity[idx] = val.clamp(0.0, 1.0);
        }
        if is_glow {
            self.glow_tag[idx] = true;
        }
    }

    pub fn cell_char(&self, cx: usize, cy: usize) -> char {
        let b = self.bits[cy * self.cell_w + cx];
        if b == 0 {
            ' '
        } else {
            char::from_u32(0x2800 + b as u32).unwrap_or(' ')
        }
    }

    pub fn cell_intensity(&self, cx: usize, cy: usize) -> f64 {
        self.intensity[cy * self.cell_w + cx]
    }

    pub fn cell_glow(&self, cx: usize, cy: usize) -> bool {
        self.glow_tag[cy * self.cell_w + cx]
    }
}

/// Palette for themeable gold/obsidian rendering.
#[derive(Clone, Copy)]
pub struct ThemePalette {
    pub name: &'static str,
    pub primary: Color,
    pub bright: Color,
    pub dim: Color,
    pub accent: Color,
    pub text: Color,
    pub muted: Color,
    pub rgb_base: (u8, u8, u8),
    pub rgb_hi: (u8, u8, u8),
    pub rgb_lo: (u8, u8, u8),
    pub rgb_ember: (u8, u8, u8),
}

pub const THEMES: &[ThemePalette] = &[
    ThemePalette {
        name: "Hermes Gold",
        primary: Color::Rgb(245, 204, 42),
        bright: Color::Rgb(255, 238, 128),
        dim: Color::Rgb(128, 102, 22),
        accent: Color::Rgb(255, 118, 28),
        text: Color::Rgb(236, 236, 236),
        muted: Color::Rgb(120, 120, 120),
        rgb_base: (238, 198, 40),
        rgb_hi: (255, 246, 165),
        rgb_lo: (96, 74, 14),
        rgb_ember: (255, 86, 24),
    },
    ThemePalette {
        name: "Hellfire Crimson",
        primary: Color::Rgb(236, 72, 46),
        bright: Color::Rgb(255, 196, 112),
        dim: Color::Rgb(116, 24, 18),
        accent: Color::Rgb(255, 148, 36),
        text: Color::Rgb(244, 230, 224),
        muted: Color::Rgb(128, 104, 98),
        rgb_base: (224, 64, 42),
        rgb_hi: (255, 220, 130),
        rgb_lo: (86, 16, 12),
        rgb_ember: (255, 230, 96),
    },
    ThemePalette {
        name: "Cyber Jade",
        primary: Color::Rgb(56, 232, 168),
        bright: Color::Rgb(176, 255, 224),
        dim: Color::Rgb(22, 108, 76),
        accent: Color::Rgb(102, 240, 255),
        text: Color::Rgb(228, 244, 238),
        muted: Color::Rgb(98, 126, 116),
        rgb_base: (52, 222, 160),
        rgb_hi: (200, 255, 235),
        rgb_lo: (16, 78, 56),
        rgb_ember: (110, 255, 240),
    },
    ThemePalette {
        name: "Solar Amber",
        primary: Color::Rgb(255, 178, 28),
        bright: Color::Rgb(255, 236, 170),
        dim: Color::Rgb(136, 86, 12),
        accent: Color::Rgb(255, 224, 72),
        text: Color::Rgb(245, 240, 225),
        muted: Color::Rgb(132, 120, 96),
        rgb_base: (248, 172, 26),
        rgb_hi: (255, 242, 185),
        rgb_lo: (98, 60, 10),
        rgb_ember: (255, 76, 28),
    },
];

pub fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    let r = (a.0 as f64 + (b.0 as f64 - a.0 as f64) * t).round() as u8;
    let g = (a.1 as f64 + (b.1 as f64 - a.1 as f64) * t).round() as u8;
    let bl = (a.2 as f64 + (b.2 as f64 - a.2 as f64) * t).round() as u8;
    Color::Rgb(r, g, bl)
}

#[inline]
fn sdist_seg(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> (f64, f64) {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let l2 = vx * vx + vy * vy;
    if l2 == 0.0 {
        return ((wx * wx + wy * wy).sqrt(), 0.0);
    }
    let t = ((wx * vx + wy * vy) / l2).clamp(0.0, 1.0);
    let dx = px - (ax + t * vx);
    let dy = py - (ay + t * vy);
    ((dx * dx + dy * dy).sqrt(), t)
}

/// Evaluates a point `(px, py)` in strictly **isotropic** space (`py` in `[-1..1]`,
/// `px` scaled by true terminal dot aspect ratio so it is NEVER distorted or stretched).
/// Returns `(on, brightness, is_glow)`.
fn eval_hell_goat(px: f64, py: f64, t: f64, blink: f64) -> (bool, f64, bool) {
    let ax = px.abs();

    // ── 1. Massive sweeping demonic ram/goat horns ─────────────────────────────
    let horn_pts: &[(f64, f64, f64)] = &[
        (0.11, -0.34, 0.148),
        (0.24, -0.52, 0.142),
        (0.42, -0.68, 0.130),
        (0.64, -0.78, 0.114),
        (0.86, -0.76, 0.094),
        (1.04, -0.62, 0.074),
        (1.13, -0.44, 0.054),
        (1.12, -0.26, 0.036),
        (1.03, -0.14, 0.021),
        (0.95, -0.11, 0.009),
    ];

    let mut horn_hit = false;
    let mut horn_val = 0.0;
    let total_segs = (horn_pts.len() - 1) as f64;
    for i in 0..(horn_pts.len() - 1) {
        let (x0, y0, r0) = horn_pts[i];
        let (x1, y1, r1) = horn_pts[i + 1];
        let (d, seg_t) = sdist_seg(ax, py, x0, y0, x1, y1);
        let r = r0 + (r1 - r0) * seg_t;
        if d < r {
            let s = (i as f64 + seg_t) / total_segs;
            let rib = (s * 22.0 * PI).sin();
            let edge = 1.0 - d / r;
            // Etched ribbed outlines with clean negative space (authentic Hermes dot-matrix vibe)
            if edge < 0.34 || rib > 0.34 {
                horn_hit = true;
                let v = if edge < 0.34 {
                    0.96
                } else {
                    0.72 + 0.20 * rib
                };
                if v > horn_val {
                    horn_val = v;
                }
            }
        }
    }

    // Brutal inner forehead horn spikes
    if py < -0.28 && py > -0.72 && ax < 0.38 {
        let (d_s, t_s) = sdist_seg(ax, py, 0.08, -0.34, 0.16, -0.58);
        if d_s < 0.036 * (1.0 - 0.70 * t_s) {
            return (true, 0.92, false);
        }
    }

    // ── 2. Flared blade-like ears angled sharply under the horns ───────────────
    let mut ear_hit = false;
    if py > -0.18 && py < 0.24 && ax > 0.34 && ax < 1.08 {
        let s = (ax - 0.34) / 0.74;
        let ey = -0.05 + 0.18 * s - 0.06 * (s * PI).sin();
        let hw = 0.115 * (1.0 - s.powf(1.15)) * (0.45 + 0.55 * (s * PI).sin());
        let dy = (py - ey).abs();
        if dy < hw && (dy > hw * 0.52 || dy < 0.013) {
            ear_hit = true;
        }
    }

    // ── 3. Angular Hell-Goat Skull, Hollowed Cheeks & Glowing Slit Eyes ────────
    let mut skull_hit = false;
    let mut skull_val = 0.0;
    if py >= -0.42 && py <= 0.54 {
        let max_w = if py < -0.22 {
            0.20 + 0.28 * ((py + 0.42) / 0.20)
        } else if py < -0.02 {
            0.48 - 0.04 * ((py + 0.22) / 0.20)
        } else if py < 0.14 {
            0.44 - 0.12 * ((py + 0.02) / 0.16)
        } else if py < 0.34 {
            0.32 - 0.12 * ((py - 0.14) / 0.20)
        } else {
            0.20 - 0.055 * ((py - 0.34) / 0.20)
        };

        if ax <= max_w {
            // Fierce slanted demonic eye sockets with glowing horizontal-slanted slits
            let eye_y_center = -0.015 + (0.24 - ax) * 0.36;
            let edx = (ax - 0.22) / 0.135;
            let edy = (py - eye_y_center) / 0.088;
            if edx * edx + edy * edy < 1.0 {
                let open_h = (1.0 - blink).max(0.18);
                let slit =
                    (py - eye_y_center).abs() < 0.023 * open_h && ax > 0.13 && ax < 0.30;
                return if slit {
                    (true, 1.0, true)
                } else {
                    (false, 0.0, false)
                };
            }

            // Deep hollowed cheek cavities
            let ch_dx = (ax - 0.235) / 0.092;
            let ch_dy = (py - 0.22 - (ax - 0.235) * 0.40) / 0.072;
            if ch_dx * ch_dx + ch_dy * ch_dy < 0.85 {
                return (false, 0.0, false);
            }

            // Angled skull nostrils
            let n_dx = (ax - 0.068) / 0.042;
            let n_dy = (py - 0.38 - (0.068 - ax) * 0.45) / 0.052;
            if n_dx * n_dx + n_dy * n_dy < 0.90 {
                return (false, 0.0, false);
            }

            // Sharp sinister snarl / mouth
            let mouth_y = 0.48 - (ax - 0.06).abs() * 0.28;
            if (py - mouth_y).abs() < 0.022 && ax < 0.135 {
                return (false, 0.0, false);
            }

            // Glowing forehead diamond rune + vertical third-eye slit
            let rune_d = ax / 0.075 + (py + 0.22).abs() / 0.105;
            if rune_d > 0.55 && rune_d < 0.92 {
                return (true, 1.0, true);
            }
            if rune_d <= 0.55 {
                let slit = ax < 0.019 && (py + 0.22).abs() < 0.070;
                return if slit {
                    (true, 1.0, true)
                } else {
                    (false, 0.0, false)
                };
            }

            // Crisp bone outlines, aggressive V-brow, central ridge & cheekbones
            let outline = ax > max_w - 0.046 || py < -0.37 || (py > 0.495 && ax < 0.15);
            let brow_y = -0.10 + (0.36 - ax) * 0.24;
            let brow = (py - brow_y).abs() < 0.036 && ax > 0.05 && ax < 0.40;
            let bridge = ax < 0.038 && py > -0.06 && py < 0.34;
            let zygoma = (py - (0.10 + (0.34 - ax) * 0.28)).abs() < 0.028
                && ax > 0.11
                && ax < 0.38;
            // Sparse stippled halftone dots for authentic ASCII/Braille texture
            let gx = ((ax + 2.0) * 26.0).round() as i32;
            let gy = ((py + 2.0) * 26.0).round() as i32;
            let bone_dot = ((gx + gy) % 3 == 0) && ax > 0.07 && py > -0.28 && py < 0.44;

            if outline || brow || bridge || zygoma {
                skull_hit = true;
                skull_val = if outline || brow { 0.96 } else { 0.86 };
            } else if bone_dot {
                skull_hit = true;
                skull_val = 0.56;
            }
        }
    }

    // ── 4. Jagged Triple-Spiked Hell-Goat Beard (with subtle eerie sway) ───────
    let sway = (t * 2.1 + py * 4.2).sin() * 0.016 * (py - 0.50).max(0.0);
    let bax = (px - sway).abs();
    if py >= 0.50 && py <= 0.98 {
        let s = (py - 0.50) / 0.48;
        let cw = 0.145 * (1.0 - s).powf(0.84) + 0.012;
        if bax <= cw {
            let strand = ((bax / cw.max(0.01)) * 2.5 * PI).sin().abs();
            if bax > cw - 0.032 || s > 0.78 || strand > 0.55 {
                return (true, 0.82 + 0.18 * (1.0 - s), false);
            }
        }
        if bax > 0.14 && bax < 0.38 && py < 0.82 {
            let sb = (py - 0.50) / 0.32;
            let spike_x = 0.16 + 0.13 * sb;
            if (bax - spike_x).abs() < 0.035 * (1.0 - sb * 0.85) {
                return (true, 0.78 * (1.0 - sb * 0.3), false);
            }
        }
    }

    // ── 5. Floating Inverted Sigil Crown between the horns ─────────────────────
    if py > -0.94 && py < -0.52 && ax < 0.22 {
        let (d_c, _) = sdist_seg(ax, py, 0.0, -0.88, 0.12, -0.60);
        let (d_b, _) = sdist_seg(ax, py, 0.0, -0.66, 0.13, -0.66);
        if d_c < 0.023 || d_b < 0.019 {
            return (true, 1.0, true);
        }
    }

    if horn_hit {
        return (true, horn_val, false);
    }
    if skull_hit {
        return (true, skull_val, false);
    }
    if ear_hit {
        return (true, 0.80, false);
    }

    // ── 6. Rising Hellfire Ember Particles drifting off the horn tips ──────────
    for i in 0..10 {
        let fi = i as f64;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let life = (t * 0.55 + fi * 0.27).rem_euclid(1.0);
        let ex = side * (0.72 + 0.42 * (fi * 1.7 + life * 2.5).sin().abs());
        let ey = -0.18 - life * 0.82;
        let dx = px - ex;
        let dy = py - ey;
        let rad = 0.0014 * (1.0 - life * 0.65);
        if dx * dx + dy * dy < rad {
            return (true, 0.90 * (1.0 - life * 0.5), true);
        }
    }

    (false, 0.0, false)
}

/// Renders the animated isotropic Braille-dot Hell Goat emblem into styled Ratatui lines.
/// Automatically locks the aspect ratio so the emblem is NEVER squished or stretched!
pub fn render_goat_lines(
    cell_w: usize,
    cell_h: usize,
    elapsed: f64,
    theme: &ThemePalette,
) -> Vec<(String, Vec<Color>)> {
    let mut canvas = BrailleCanvas::new(cell_w, cell_h);
    let dw = canvas.dot_w() as f64;
    let dh = canvas.dot_h() as f64;

    // True isotropic scale: py always spans [-1.05..1.05], and px preserves 1:1 square dots!
    // (Braille dots in standard monospace fonts are nearly square because 2 cols ≈ 4 rows height.)
    let dot_aspect = dw / dh;
    let half_span_x = dot_aspect * 1.08;

    // Gentle menacing floating hover
    let bob = (elapsed * 1.8).sin() * 0.025;

    // Periodic natural blink every ~4.0s
    let blink_cycle = elapsed.rem_euclid(4.0);
    let blink = if blink_cycle > 3.74 {
        let p = (blink_cycle - 3.74) / 0.26;
        (p * PI).sin().powi(2)
    } else {
        0.0
    };

    // Crisp bottom-to-top or top-to-bottom startup summon reveal (0.85s)
    let reveal = (elapsed / 0.85).clamp(0.0, 1.0);
    let reveal_y = -1.08 + reveal * 2.22;

    for y in 0..canvas.dot_h() {
        let py = ((y as f64 / (dh - 1.0)) * 2.0 - 1.0) * 1.04 - bob;
        if py > reveal_y {
            continue;
        }
        for x in 0..canvas.dot_w() {
            let px = ((x as f64 / (dw - 1.0)) * 2.0 - 1.0) * half_span_x;
            let (on, val, is_glow) = eval_hell_goat(px, py, elapsed, blink);
            if on {
                let scan_boost = if (reveal_y - py).abs() < 0.08 && reveal < 0.99 {
                    1.0
                } else {
                    val
                };
                canvas.set_dot(x as i32, y as i32, scan_boost, is_glow);
            }
        }
    }

    // Smooth diagonal metallic sheen + fiery pulse on glowing eyes/rune/embers
    let wave_pos = (elapsed * 0.90).rem_euclid(3.2) - 1.2;
    let ember_pulse = 0.55 + 0.45 * (elapsed * 3.8).sin();

    let mut rows = Vec::with_capacity(cell_h);
    for cy in 0..cell_h {
        let mut line = String::with_capacity(cell_w * 3);
        let mut colors = Vec::with_capacity(cell_w);
        for cx in 0..cell_w {
            let ch = canvas.cell_char(cx, cy);
            line.push(ch);
            if ch == ' ' {
                colors.push(Color::Reset);
                continue;
            }
            if canvas.cell_glow(cx, cy) {
                colors.push(lerp_rgb(theme.rgb_ember, theme.rgb_hi, ember_pulse));
                continue;
            }

            let base_i = canvas.cell_intensity(cx, cy);
            let nx = cx as f64 / (cell_w.max(1) as f64);
            let ny = cy as f64 / (cell_h.max(1) as f64);
            let diag = nx * 0.72 + ny * 0.48;
            let shimmer = (-((diag - wave_pos) * 5.0).powi(2)).exp();
            let color = if shimmer > 0.30 {
                lerp_rgb(theme.rgb_base, theme.rgb_hi, shimmer)
            } else if base_i > 0.70 {
                lerp_rgb(theme.rgb_base, theme.rgb_hi, (base_i - 0.70) * 1.1)
            } else {
                lerp_rgb(theme.rgb_lo, theme.rgb_base, base_i / 0.70)
            };
            colors.push(color);
        }
        rows.push((line, colors));
    }

    rows
}
