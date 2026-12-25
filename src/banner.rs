use crate::goat::{lerp_rgb, ThemePalette};
use ratatui::{
    style::Style,
    text::{Line, Span},
};

/// Retro 3D block-art AZAZEL banner matching the Hermes Agent header aesthetic.
const BANNER_LINES: &[&str] = &[
    " █████╗ ███████╗ █████╗ ███████╗███████╗██╗     ",
    "██╔══██╗╚══███╔╝██╔══██╗╚══███╔╝██╔════╝██║     ",
    "███████║  ███╔╝ ███████║  ███╔╝ █████╗  ██║     ",
    "██╔══██║ ███╔╝  ██╔══██║ ███╔╝  ██╔══╝  ██║     ",
    "██║  ██║███████╗██║  ██║███████╗███████╗███████╗",
    "╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝╚══════╝╚══════╝╚══════╝",
];

pub fn render_banner(elapsed: f64, theme: &ThemePalette, max_width: u16) -> Vec<Line<'static>> {
    if max_width < 52 {
        let wave = (elapsed * 1.4).sin() * 0.5 + 0.5;
        let c = lerp_rgb(theme.rgb_base, theme.rgb_hi, wave);
        return vec![Line::from(vec![
            Span::styled("  ◆ ", Style::default().fg(theme.accent)),
            Span::styled("AZAZEL", Style::default().fg(c)),
            Span::styled("  [AGENT SUITE]", Style::default().fg(theme.dim)),
        ])];
    }

    let sweep = (elapsed * 0.65).rem_euclid(1.8) - 0.35;
    let total_rows = BANNER_LINES.len() as f64;

    BANNER_LINES
        .iter()
        .enumerate()
        .map(|(row_idx, raw)| {
            let row_t = row_idx as f64 / (total_rows - 1.0);
            let row_base = if row_t < 0.55 {
                lerp_rgb(theme.rgb_hi, theme.rgb_base, row_t / 0.55)
            } else {
                lerp_rgb(theme.rgb_base, theme.rgb_lo, (row_t - 0.55) / 0.45)
            };

            let chars: Vec<char> = raw.chars().collect();
            let len = chars.len() as f64;
            let mut spans = Vec::with_capacity(chars.len());
            for (ci, ch) in chars.into_iter().enumerate() {
                if ch == ' ' {
                    spans.push(Span::raw(" "));
                    continue;
                }
                let nx = ci as f64 / len;
                let shimmer = (-((nx - sweep) * 8.0).powi(2)).exp();
                let color = if shimmer > 0.25 {
                    lerp_rgb(theme.rgb_base, theme.rgb_hi, (shimmer + 0.15).clamp(0.0, 1.0))
                } else {
                    row_base
                };
                spans.push(Span::styled(ch.to_string(), Style::default().fg(color)));
            }
            Line::from(spans)
        })
        .collect()
}
