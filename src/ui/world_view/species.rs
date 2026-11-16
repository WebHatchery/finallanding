//! Seeded, species-specific silhouettes for map resource nodes.

use crate::data::NodeKind;
use crate::ui::camera::{tile_center, tile_size};
use crate::ui::theme::CYAN;
use crate::world::{ResourceNode, Tile};
use macroquad::prelude::*;
use macroquad_toolkit::colors::{darken, lighten, with_alpha};

fn hash(tile: Tile, salt: u32) -> f32 {
    let mut h = (tile.x as u32).wrapping_mul(374_761_393)
        ^ (tile.y as u32).wrapping_mul(668_265_263)
        ^ salt.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h & 0xffff) as f32 / 65535.0
}

fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.0)
}

/// Draw the registry species as a silhouette first, then use its color as an
/// accent so related finds remain recognizable without relying on hue.
pub fn draw_node(node: &ResourceNode, time: f32) {
    let center = tile_center(node.tile);
    let size = tile_size();
    let fullness = (node.amount / node.max_amount.max(1.0)).clamp(0.15, 1.0);
    let find = node.find_def();
    let id = find.map_or("", |def| def.id.as_str());
    let color = find.map_or(CYAN, |def| {
        Color::from_rgba(def.color[0], def.color[1], def.color[2], 255)
    });
    match node.kind {
        NodeKind::Wreckage => wreckage(node.tile, center, size, fullness),
        NodeKind::FibreGrove => fibre(node.tile, center, size, id, color, time),
        NodeKind::StoneOutcrop => stone(node.tile, center, size, id, color, fullness),
        NodeKind::OreVein => ore(node.tile, center, size, id, color, fullness, time),
        NodeKind::Forage => forage(node.tile, center, size, id, color, fullness),
        NodeKind::Ruin => ruin(node.tile, center, size, id, color, fullness, time),
    }
}

fn wreckage(tile: Tile, center: Vec2, size: f32, fullness: f32) {
    let radius = size * (0.3 + fullness * 0.25);
    let tilt = hash(tile, 1) * std::f32::consts::TAU;
    let point = |angle: f32, distance: f32| {
        center + vec2((tilt + angle).cos(), (tilt + angle).sin()) * radius * distance
    };
    draw_ellipse(
        center.x + 3.0,
        center.y + 4.0,
        radius * 0.9,
        radius * 0.55,
        tilt,
        Color::new(0.0, 0.0, 0.0, 0.3),
    );
    draw_triangle(
        point(0.0, 1.0),
        point(2.2, 0.8),
        point(4.1, 1.1),
        rgb(0.42, 0.44, 0.47),
    );
    draw_triangle(
        point(1.0, 0.9),
        point(3.0, 1.0),
        point(5.0, 0.6),
        rgb(0.33, 0.35, 0.38),
    );
    draw_circle(
        point(0.5, 0.4).x,
        point(0.5, 0.4).y,
        radius * 0.18,
        rgb(0.62, 0.36, 0.2),
    );
    draw_line(
        point(0.0, 1.0).x,
        point(0.0, 1.0).y,
        point(3.0, 1.0).x,
        point(3.0, 1.0).y,
        1.5,
        rgb(0.6, 0.62, 0.65),
    );
}

fn fibre(tile: Tile, center: Vec2, size: f32, id: &str, color: Color, time: f32) {
    match id {
        "barkweave" => barkweave(center, size, color),
        "spinegrass" => spinegrass(tile, center, size, color),
        "glassvine" => glassvine(tile, center, size, color, time),
        _ => silk_reeds(tile, center, size, color, time),
    }
}

fn silk_reeds(tile: Tile, center: Vec2, size: f32, color: Color, time: f32) {
    for i in 0..5 {
        let sway = (hash(tile, i) - 0.5) * size * 0.35 + (time * 1.3 + i as f32).sin() * 2.0;
        let base_x = center.x + (i as f32 - 2.0) * size * 0.13;
        let base_y = center.y + size * 0.33;
        let tip = vec2(
            base_x + sway,
            center.y - size * (0.25 + hash(tile, i + 5) * 0.2),
        );
        draw_line(base_x, base_y, tip.x, tip.y, 2.2, darken(color, 0.25));
        for grain in 0..4 {
            let offset = (grain as f32 - 1.5) * size * 0.07;
            draw_ellipse(
                tip.x + offset,
                tip.y + offset.abs() * 0.35,
                size * 0.045,
                size * 0.1,
                -0.3,
                lighten(color, 0.18),
            );
        }
    }
}

fn barkweave(center: Vec2, size: f32, color: Color) {
    let trunk = darken(color, 0.3);
    draw_ellipse(
        center.x,
        center.y + size * 0.12,
        size * 0.22,
        size * 0.4,
        0.0,
        trunk,
    );
    for side in [-1.0, 1.0] {
        let branch = center + vec2(side * size * 0.08, -size * 0.15);
        let tip = center + vec2(side * size * 0.34, -size * 0.48);
        draw_line(
            center.x,
            center.y + size * 0.1,
            branch.x,
            branch.y,
            4.0,
            trunk,
        );
        draw_line(branch.x, branch.y, tip.x, tip.y, 3.0, trunk);
        draw_line(
            tip.x,
            tip.y,
            tip.x + side * size * 0.12,
            tip.y - size * 0.1,
            2.0,
            color,
        );
        draw_circle(branch.x, branch.y, size * 0.12, color);
    }
    draw_line(
        center.x - size * 0.18,
        center.y + size * 0.18,
        center.x + size * 0.18,
        center.y - size * 0.12,
        2.0,
        lighten(color, 0.2),
    );
    draw_line(
        center.x - size * 0.16,
        center.y - size * 0.04,
        center.x + size * 0.16,
        center.y + size * 0.25,
        2.0,
        lighten(color, 0.2),
    );
}

fn spinegrass(tile: Tile, center: Vec2, size: f32, color: Color) {
    let base = center + vec2(0.0, size * 0.3);
    for i in 0..9 {
        let angle =
            -std::f32::consts::FRAC_PI_2 + (i as f32 - 4.0) * 0.22 + (hash(tile, i) - 0.5) * 0.12;
        let length = size * (0.35 + hash(tile, i + 11) * 0.25);
        let tip = base + vec2(angle.cos(), angle.sin()) * length;
        let side = vec2(-angle.sin(), angle.cos()) * size * 0.07;
        draw_triangle(
            base - side,
            base + side,
            tip,
            if i % 2 == 0 {
                color
            } else {
                darken(color, 0.15)
            },
        );
    }
    draw_circle(base.x, base.y, size * 0.1, darken(color, 0.3));
}

fn glassvine(tile: Tile, center: Vec2, size: f32, color: Color, time: f32) {
    let points = [
        center + vec2(-size * 0.35, size * 0.32),
        center + vec2(-size * 0.18, -size * 0.04),
        center + vec2(size * 0.05, size * 0.18),
        center + vec2(size * 0.28, -size * 0.35),
    ];
    for pair in points.windows(2) {
        draw_line(
            pair[0].x,
            pair[0].y,
            pair[1].x,
            pair[1].y,
            2.5,
            darken(color, 0.25),
        );
    }
    for (i, point) in points.iter().enumerate().skip(1) {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let leaf = *point + vec2(side * size * 0.13, 0.0);
        draw_poly(leaf.x, leaf.y, 4, size * 0.11, 45.0, lighten(color, 0.15));
        draw_line(point.x, point.y, leaf.x, leaf.y, 1.5, darken(color, 0.2));
    }
    let sway = (hash(tile, 7) - 0.5) * 4.0 + (time * 0.8).sin() * 2.0;
    draw_circle(center.x + sway, center.y - size * 0.36, size * 0.06, CYAN);
}

fn stone(tile: Tile, center: Vec2, mut size: f32, id: &str, color: Color, fullness: f32) {
    size *= 0.72 + fullness * 0.28;
    let radius = size * 0.38;
    draw_ellipse(
        center.x + 3.0,
        center.y + 5.0,
        radius,
        radius * 0.48,
        0.0,
        Color::new(0.0, 0.0, 0.0, 0.3),
    );
    match id {
        "glassrock" => crystal_cluster(tile, center, size, color, 3, 0.75),
        "sunstone" => sunstone(center, size, color),
        "limestone" => limestone(center, size, color),
        _ => basalt(tile, center, size, color),
    }
}

fn basalt(tile: Tile, center: Vec2, size: f32, color: Color) {
    let rotation = hash(tile, 2) * 25.0;
    draw_poly(
        center.x - size * 0.08,
        center.y + size * 0.08,
        6,
        size * 0.34,
        rotation,
        darken(color, 0.25),
    );
    draw_poly(
        center.x + size * 0.08,
        center.y - size * 0.1,
        5,
        size * 0.27,
        -rotation,
        color,
    );
    draw_line(
        center.x - size * 0.22,
        center.y + size * 0.04,
        center.x + size * 0.03,
        center.y - size * 0.28,
        2.0,
        lighten(color, 0.24),
    );
}

fn limestone(center: Vec2, size: f32, color: Color) {
    for (index, width) in [0.64, 0.48, 0.3].into_iter().enumerate() {
        let offset = (index as f32 - 1.0) * size * 0.15;
        let half = size * width * 0.5;
        let y = center.y + offset;
        draw_rectangle(
            center.x - half,
            y - size * 0.09,
            half * 2.0,
            size * 0.18,
            if index % 2 == 0 {
                color
            } else {
                darken(color, 0.12)
            },
        );
        draw_line(
            center.x - half,
            y - size * 0.09,
            center.x + half,
            y - size * 0.09,
            1.5,
            lighten(color, 0.25),
        );
    }
}

fn sunstone(center: Vec2, size: f32, color: Color) {
    let radius = size * 0.25;
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::TAU / 8.0;
        let outer = center + vec2(angle.cos(), angle.sin()) * size * 0.44;
        let inner = center + vec2(angle.cos(), angle.sin()) * radius;
        draw_line(
            inner.x,
            inner.y,
            outer.x,
            outer.y,
            2.0,
            lighten(color, 0.25),
        );
    }
    draw_poly(center.x, center.y, 8, radius, 22.5, color);
    draw_poly(
        center.x - size * 0.05,
        center.y - size * 0.05,
        4,
        radius * 0.42,
        45.0,
        lighten(color, 0.3),
    );
}

fn ore(tile: Tile, center: Vec2, size: f32, id: &str, color: Color, fullness: f32, time: f32) {
    draw_ellipse(
        center.x + 3.0,
        center.y + 4.0,
        size * 0.38,
        size * 0.25,
        0.0,
        Color::new(0.0, 0.0, 0.0, 0.3),
    );
    if matches!(id, "cobalt_glass" | "singing_quartz") {
        let height = if id == "singing_quartz" { 0.9 } else { 0.68 };
        crystal_cluster(tile, center, size, color, 4, height);
        if id == "singing_quartz" {
            let pulse = 0.55 + 0.35 * (time * 2.0).sin();
            draw_circle_lines(
                center.x,
                center.y + size * 0.1,
                size * (0.35 + pulse * 0.08),
                1.2,
                with_alpha(lighten(color, 0.35), pulse),
            );
        }
        return;
    }
    draw_poly(
        center.x,
        center.y + size * 0.05,
        7,
        size * (0.34 + fullness * 0.08),
        hash(tile, 3) * 20.0,
        rgb(0.24, 0.25, 0.28),
    );
    match id {
        "verdigris" => {
            for i in 0..4 {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let start = center + vec2(side * size * 0.22, size * (i as f32 - 1.5) * 0.07);
                let end = center + vec2(-side * size * 0.12, size * (0.25 - i as f32 * 0.1));
                draw_line(start.x, start.y, end.x, end.y, 2.0, color);
            }
        }
        "rustiron" => {
            draw_poly(
                center.x,
                center.y - size * 0.05,
                5,
                size * 0.23,
                14.0,
                darken(color, 0.1),
            );
            draw_line(
                center.x - size * 0.2,
                center.y + size * 0.08,
                center.x + size * 0.13,
                center.y - size * 0.2,
                2.5,
                lighten(color, 0.28),
            );
        }
        _ => {
            for i in 0..4 {
                let angle = hash(tile, i) * std::f32::consts::TAU;
                let point = center + vec2(angle.cos(), angle.sin()) * size * 0.2;
                draw_poly(point.x, point.y, 4, 3.5, angle.to_degrees(), color);
            }
        }
    }
}

fn crystal_cluster(tile: Tile, center: Vec2, size: f32, color: Color, count: u32, height: f32) {
    let base = center + vec2(0.0, size * 0.2);
    for i in 0..count {
        let spread = (i as f32 - (count - 1) as f32 * 0.5) * size * 0.17;
        let variation = 0.82 + hash(tile, i + 30) * 0.35;
        let tip = base
            + vec2(
                spread + (hash(tile, i + 6) - 0.5) * size * 0.1,
                -size * height * variation,
            );
        let half = size * (0.08 + hash(tile, i + 50) * 0.025);
        let left = vec2(base.x + spread - half, base.y);
        let right = vec2(base.x + spread + half, base.y);
        draw_triangle(left, right, tip, darken(color, 0.2));
        draw_triangle(
            vec2(base.x + spread, base.y),
            right,
            tip,
            lighten(color, 0.2),
        );
        draw_line(
            tip.x,
            tip.y,
            base.x + spread,
            base.y,
            1.3,
            lighten(color, 0.42),
        );
    }
    draw_line(
        center.x - size * 0.4,
        base.y,
        center.x + size * 0.4,
        base.y,
        2.0,
        darken(color, 0.25),
    );
}

fn forage(tile: Tile, center: Vec2, size: f32, id: &str, color: Color, fullness: f32) {
    match id {
        "ember_tuber" => tubers(center, size, color, fullness),
        "veilcap" => veilcaps(tile, center, size, color, fullness),
        "reedgrain" => reedgrain(tile, center, size, color),
        "bitterleaf" => bitterleaf(tile, center, size, color),
        "sweetpod" => sweetpod(tile, center, size, color),
        "shellback" => shellbacks(center, size, color, fullness),
        _ => glowfruit(tile, center, size, color, fullness),
    }
}

fn glowfruit(tile: Tile, center: Vec2, size: f32, color: Color, fullness: f32) {
    draw_circle(
        center.x,
        center.y + size * 0.05,
        size * 0.38,
        rgb(0.17, 0.32, 0.18),
    );
    draw_circle(
        center.x + size * 0.14,
        center.y - size * 0.1,
        size * 0.23,
        rgb(0.21, 0.4, 0.22),
    );
    let berries = (fullness * 7.0) as u32;
    for i in 0..berries {
        let angle = hash(tile, i + 3) * std::f32::consts::TAU;
        let point = center + vec2(angle.cos(), angle.sin()) * size * 0.23;
        draw_circle(point.x, point.y, size * 0.055, color);
        draw_circle(point.x, point.y, size * 0.11, with_alpha(color, 0.18));
    }
}

fn tubers(center: Vec2, size: f32, color: Color, fullness: f32) {
    let soil = rgb(0.24, 0.2, 0.15);
    draw_ellipse(
        center.x,
        center.y + size * 0.23,
        size * 0.42,
        size * 0.16,
        0.0,
        soil,
    );
    let roots = 1 + (fullness * 2.0) as usize;
    for index in 0..roots {
        let offset = (index as f32 - (roots - 1) as f32 * 0.5) * 0.22;
        let x = center.x + offset * size;
        let y = center.y + size * (0.12 - index as f32 * 0.03);
        draw_ellipse(
            x,
            y,
            size * 0.12,
            size * 0.26,
            offset * 0.9,
            if index == 1 {
                color
            } else {
                darken(color, 0.12)
            },
        );
        draw_line(
            x - size * 0.04,
            y - size * 0.15,
            x + size * 0.04,
            y + size * 0.16,
            1.2,
            lighten(color, 0.28),
        );
    }
    draw_line(
        center.x,
        center.y - size * 0.3,
        center.x + size * 0.04,
        center.y - size * 0.05,
        2.0,
        rgb(0.38, 0.55, 0.24),
    );
}

fn veilcaps(tile: Tile, center: Vec2, size: f32, color: Color, fullness: f32) {
    let mushrooms = 1 + (fullness * 2.0) as u32;
    for i in 0..mushrooms {
        let x = center.x + (i as f32 - (mushrooms - 1) as f32 * 0.5) * size * 0.25;
        let height = size * (0.32 + hash(tile, i) * 0.12);
        let top = center.y - height;
        draw_line(
            x,
            center.y + size * 0.3,
            x,
            top,
            size * 0.08,
            lighten(color, 0.18),
        );
        draw_ellipse(x, top, size * 0.18, size * 0.11, 0.0, color);
        draw_ellipse(
            x,
            top + size * 0.04,
            size * 0.13,
            size * 0.04,
            0.0,
            lighten(color, 0.25),
        );
        draw_circle(x - size * 0.05, top - size * 0.015, size * 0.025, WHITE);
    }
}

fn reedgrain(tile: Tile, center: Vec2, size: f32, color: Color) {
    for i in 0..5 {
        let sway = (hash(tile, i) - 0.5) * size * 0.32;
        let x = center.x + (i as f32 - 2.0) * size * 0.12;
        let tip = vec2(
            x + sway,
            center.y - size * (0.25 + hash(tile, i + 9) * 0.18),
        );
        draw_line(
            x,
            center.y + size * 0.3,
            tip.x,
            tip.y,
            2.0,
            darken(color, 0.24),
        );
        for grain in 0..4 {
            let side = if grain % 2 == 0 { -1.0 } else { 1.0 };
            let y = tip.y + grain as f32 * size * 0.055;
            draw_ellipse(
                tip.x + side * size * 0.055,
                y,
                size * 0.045,
                size * 0.08,
                side * 0.45,
                color,
            );
        }
    }
}

fn bitterleaf(tile: Tile, center: Vec2, size: f32, color: Color) {
    let base = center + vec2(0.0, size * 0.3);
    for i in 0..6 {
        let angle = -std::f32::consts::FRAC_PI_2 + (i as f32 - 2.5) * 0.34;
        let length = size * (0.36 + hash(tile, i) * 0.12);
        let tip = base + vec2(angle.cos(), angle.sin()) * length;
        let side = vec2(-angle.sin(), angle.cos()) * size * 0.09;
        draw_triangle(base, tip + side, tip - side, color);
        draw_line(base.x, base.y, tip.x, tip.y, 1.0, lighten(color, 0.24));
    }
}

fn sweetpod(tile: Tile, center: Vec2, size: f32, color: Color) {
    let points = [
        center + vec2(-size * 0.4, size * 0.28),
        center + vec2(-size * 0.18, -size * 0.06),
        center + vec2(size * 0.08, size * 0.18),
        center + vec2(size * 0.38, -size * 0.32),
    ];
    for segment in points.windows(2) {
        draw_line(
            segment[0].x,
            segment[0].y,
            segment[1].x,
            segment[1].y,
            2.0,
            darken(color, 0.25),
        );
    }
    for (i, point) in points.iter().enumerate() {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        draw_ellipse(
            point.x + side * size * 0.08,
            point.y,
            size * 0.08,
            size * 0.14,
            side * 0.35,
            if hash(tile, i as u32 + 17) > 0.5 {
                color
            } else {
                lighten(color, 0.16)
            },
        );
    }
}

fn shellbacks(center: Vec2, size: f32, color: Color, fullness: f32) {
    let count = 1 + (fullness * 2.0) as u32;
    for i in 0..count {
        let offset = (i as f32 - (count - 1) as f32 * 0.5) * size * 0.26;
        let x = center.x + offset;
        let y = center.y + size * (0.08 + (i % 2) as f32 * 0.11);
        let shell = darken(color, 0.08);
        draw_ellipse(x, y, size * 0.22, size * 0.14, 0.0, shell);
        draw_ellipse(x, y - size * 0.04, size * 0.18, size * 0.13, 0.0, color);
        for rib in [-0.08, 0.0, 0.08] {
            draw_line(
                x + rib * size,
                y - size * 0.14,
                x + rib * size * 0.7,
                y + size * 0.04,
                1.2,
                darken(color, 0.3),
            );
        }
        for side in [-1.0, 1.0] {
            draw_line(
                x + side * size * 0.12,
                y + size * 0.08,
                x + side * size * 0.2,
                y + size * 0.18,
                2.0,
                darken(color, 0.25),
            );
        }
        draw_poly(
            x + size * 0.2,
            y + size * 0.02,
            3,
            size * 0.07,
            90.0,
            lighten(color, 0.1),
        );
    }
}

fn ruin(tile: Tile, center: Vec2, size: f32, id: &str, color: Color, fullness: f32, time: f32) {
    match id {
        "glyph_stones" => glyph_stones(tile, center, size, color, fullness),
        "dormant_engine" => dormant_engine(center, size, color),
        "crystal_archive" => {
            let glow = 0.25 + 0.15 * (time * 0.8).sin();
            draw_circle(
                center.x,
                center.y,
                size * 0.8,
                with_alpha(color, glow * fullness),
            );
            crystal_cluster(tile, center, size, color, 5, 0.9);
            draw_circle_lines(center.x, center.y, size * 0.34, 1.2, with_alpha(CYAN, glow));
        }
        _ => glyph_stones(tile, center, size, color, fullness),
    }
}

fn glyph_stones(tile: Tile, center: Vec2, size: f32, color: Color, fullness: f32) {
    draw_ellipse(
        center.x,
        center.y + size * 0.3,
        size * 0.46,
        size * 0.13,
        0.0,
        Color::new(0.0, 0.0, 0.0, 0.3),
    );
    for i in 0..3 {
        let x = center.x + (i as f32 - 1.0) * size * 0.28;
        let height = size * (0.34 + hash(tile, i + 70) * 0.23) * (0.72 + fullness * 0.28);
        let top = center.y + size * 0.22 - height;
        let width = size * 0.15;
        draw_rectangle(x - width * 0.5, top, width, height, darken(color, 0.22));
        draw_triangle(
            vec2(x - width * 0.5, top + 2.0),
            vec2(x + width * 0.5, top + 2.0),
            vec2(x, top - size * 0.08),
            color,
        );
        draw_line(
            x - width * 0.2,
            top + height * 0.3,
            x + width * 0.2,
            top + height * 0.3,
            1.5,
            lighten(color, 0.25),
        );
        draw_line(
            x,
            top + height * 0.38,
            x,
            top + height * 0.72,
            1.5,
            lighten(color, 0.25),
        );
    }
}

fn dormant_engine(center: Vec2, size: f32, color: Color) {
    let dark = darken(color, 0.38);
    draw_poly(center.x, center.y, 8, size * 0.38, 22.5, dark);
    draw_circle_lines(center.x, center.y, size * 0.3, 3.0, color);
    draw_circle_lines(center.x, center.y, size * 0.18, 2.0, lighten(color, 0.2));
    for i in 0..4 {
        let angle = i as f32 * std::f32::consts::FRAC_PI_2;
        let point = center + vec2(angle.cos(), angle.sin()) * size * 0.34;
        draw_rectangle(point.x - 2.0, point.y - 2.0, 4.0, 4.0, lighten(color, 0.25));
        draw_line(center.x, center.y, point.x, point.y, 1.4, color);
    }
    draw_circle(center.x, center.y, size * 0.07, CYAN);
}
