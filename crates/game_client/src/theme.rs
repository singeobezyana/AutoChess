use bevy::prelude::*;
use game_core::elements::Element;
use game_core::items::ItemId;
use hexx::{Hex, HexLayout, HexOrientation};

pub const HEX_RADIUS: f32 = 1.34;

/// Switchable visual themes covering both 3D scene lighting/materials and HUD palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeId {
    /// 玄夜黑金 — Deep obsidian slate with imperial gold accents.
    #[default]
    ObsidianNight,
    /// 青玉水墨 — Bright celadon parchment with dark ink & jade accents.
    JadeInk,
    /// 赤焰熔炉 — Volcanic charcoal with molten amber & bronze accents.
    CrimsonForge,
}

impl ThemeId {
    pub fn next(self) -> Self {
        match self {
            ThemeId::ObsidianNight => ThemeId::JadeInk,
            ThemeId::JadeInk => ThemeId::CrimsonForge,
            ThemeId::CrimsonForge => ThemeId::ObsidianNight,
        }
    }

    pub fn palette(self) -> ThemePalette {
        match self {
            ThemeId::ObsidianNight => ThemePalette {
                clear_color: Color::srgb(0.045, 0.062, 0.10),
                pedestal_color: Color::srgb(0.065, 0.085, 0.13),
                ambient_color: Color::srgb(0.68, 0.76, 0.90),
                ambient_brightness: 440.0,
                sun_color: Color::srgb(1.0, 0.96, 0.90),
                sun_illuminance: 14_500.0,
                player_tile: Color::srgb(0.14, 0.27, 0.30),
                enemy_tile: Color::srgb(0.24, 0.15, 0.23),
                hover_tile: Color::srgb(0.38, 0.66, 0.56),
                selected_tile: Color::srgb(0.92, 0.76, 0.24),
                panel_bg: Color::srgba(0.06, 0.085, 0.13, 0.90),
                panel_alt_bg: Color::srgba(0.08, 0.115, 0.175, 0.86),
                panel_border: Color::srgba(0.32, 0.44, 0.58, 0.55),
                card_bg: Color::srgb(0.11, 0.15, 0.22),
                accent_gold: Color::srgb(0.97, 0.85, 0.46),
                accent_cyan: Color::srgb(0.56, 0.86, 1.0),
                text_primary: Color::srgb(0.92, 0.95, 0.98),
                text_muted: Color::srgb(0.72, 0.78, 0.86),
                btn_primary: Color::srgb(0.16, 0.58, 0.34),
                btn_secondary: Color::srgb(0.20, 0.34, 0.54),
                btn_neutral: Color::srgb(0.24, 0.29, 0.38),
                btn_danger: Color::srgb(0.60, 0.22, 0.24),
                btn_text: Color::WHITE,
            },
            ThemeId::JadeInk => ThemePalette {
                clear_color: Color::srgb(0.84, 0.89, 0.86),
                pedestal_color: Color::srgb(0.77, 0.83, 0.79),
                ambient_color: Color::srgb(0.95, 0.97, 0.94),
                ambient_brightness: 720.0,
                sun_color: Color::srgb(1.0, 0.98, 0.92),
                sun_illuminance: 16_500.0,
                player_tile: Color::srgb(0.46, 0.68, 0.60),
                enemy_tile: Color::srgb(0.74, 0.63, 0.58),
                hover_tile: Color::srgb(0.30, 0.74, 0.58),
                selected_tile: Color::srgb(0.94, 0.74, 0.22),
                panel_bg: Color::srgba(0.93, 0.95, 0.92, 0.94),
                panel_alt_bg: Color::srgba(0.87, 0.91, 0.88, 0.92),
                panel_border: Color::srgba(0.24, 0.46, 0.40, 0.55),
                card_bg: Color::srgb(0.86, 0.90, 0.87),
                accent_gold: Color::srgb(0.58, 0.38, 0.08),
                accent_cyan: Color::srgb(0.10, 0.44, 0.42),
                text_primary: Color::srgb(0.10, 0.15, 0.16),
                text_muted: Color::srgb(0.26, 0.34, 0.35),
                btn_primary: Color::srgb(0.14, 0.52, 0.40),
                btn_secondary: Color::srgb(0.22, 0.44, 0.56),
                btn_neutral: Color::srgb(0.34, 0.42, 0.44),
                btn_danger: Color::srgb(0.68, 0.24, 0.24),
                btn_text: Color::WHITE,
            },
            ThemeId::CrimsonForge => ThemePalette {
                clear_color: Color::srgb(0.09, 0.045, 0.05),
                pedestal_color: Color::srgb(0.13, 0.065, 0.07),
                ambient_color: Color::srgb(0.92, 0.72, 0.62),
                ambient_brightness: 430.0,
                sun_color: Color::srgb(1.0, 0.86, 0.72),
                sun_illuminance: 15_000.0,
                player_tile: Color::srgb(0.34, 0.24, 0.18),
                enemy_tile: Color::srgb(0.26, 0.11, 0.14),
                hover_tile: Color::srgb(0.85, 0.52, 0.22),
                selected_tile: Color::srgb(1.0, 0.82, 0.28),
                panel_bg: Color::srgba(0.11, 0.055, 0.06, 0.91),
                panel_alt_bg: Color::srgba(0.16, 0.08, 0.085, 0.88),
                panel_border: Color::srgba(0.76, 0.38, 0.22, 0.58),
                card_bg: Color::srgb(0.18, 0.09, 0.10),
                accent_gold: Color::srgb(1.0, 0.74, 0.34),
                accent_cyan: Color::srgb(0.98, 0.60, 0.36),
                text_primary: Color::srgb(0.97, 0.92, 0.88),
                text_muted: Color::srgb(0.82, 0.70, 0.64),
                btn_primary: Color::srgb(0.74, 0.32, 0.14),
                btn_secondary: Color::srgb(0.54, 0.24, 0.32),
                btn_neutral: Color::srgb(0.34, 0.22, 0.22),
                btn_danger: Color::srgb(0.68, 0.16, 0.18),
                btn_text: Color::WHITE,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub clear_color: Color,
    pub pedestal_color: Color,
    pub ambient_color: Color,
    pub ambient_brightness: f32,
    pub sun_color: Color,
    pub sun_illuminance: f32,
    pub player_tile: Color,
    pub enemy_tile: Color,
    pub hover_tile: Color,
    pub selected_tile: Color,
    pub panel_bg: Color,
    pub panel_alt_bg: Color,
    pub panel_border: Color,
    pub card_bg: Color,
    pub accent_gold: Color,
    pub accent_cyan: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub btn_primary: Color,
    pub btn_secondary: Color,
    pub btn_neutral: Color,
    pub btn_danger: Color,
    pub btn_text: Color,
}

pub fn make_hex_layout() -> HexLayout {
    // Center the 7x6 pointy-top odd-r board symmetrically around world (0, 0, 0):
    // In `hexx 0.19`, `invert_y: true` maps +r (increasing row 0 -> 5) to +Y -> +Z in 3D,
    // so Enemy rows 0..2 sit at negative Z (TOP of screen) and Player rows 3..5 sit at
    // positive Z (BOTTOM of screen, closest to camera, attacking UPWARD toward -Z).
    let half_w = 3.25 * 3.0_f32.sqrt() * HEX_RADIUS;
    let half_h = 3.75 * HEX_RADIUS;
    HexLayout {
        orientation: HexOrientation::Pointy,
        origin: Vec2::new(-half_w, -half_h),
        hex_size: Vec2::splat(HEX_RADIUS),
        invert_x: false,
        invert_y: true,
    }
}

pub fn hex_to_world(layout: &HexLayout, hex: Hex, y: f32) -> Vec3 {
    let p = layout.hex_to_world_pos(hex);
    Vec3::new(p.x, y, p.y)
}

pub fn world_to_hex(layout: &HexLayout, world: Vec3) -> Hex {
    layout.world_pos_to_hex(Vec2::new(world.x, world.z))
}

pub fn element_color(elem: Element) -> Color {
    match elem {
        Element::Metal => Color::srgb(0.95, 0.80, 0.30),
        Element::Wood => Color::srgb(0.24, 0.78, 0.38),
        Element::Water => Color::srgb(0.22, 0.62, 0.96),
        Element::Fire => Color::srgb(0.95, 0.32, 0.18),
        Element::Earth => Color::srgb(0.76, 0.56, 0.30),
        Element::Chaos => Color::srgb(0.76, 0.32, 0.95),
    }
}

pub fn item_badge_color(id: ItemId) -> Color {
    if let Some(e) = id.orb_element() {
        element_color(e)
    } else {
        Color::srgb(0.95, 0.72, 0.26)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::board::{all_board_hexes, offset_to_hex};

    #[test]
    fn test_player_bottom_enemy_top_and_centered() {
        let layout = make_hex_layout();
        let enemy_back = hex_to_world(&layout, offset_to_hex(3, 0), 0.0);
        let enemy_front = hex_to_world(&layout, offset_to_hex(3, 2), 0.0);
        let player_front = hex_to_world(&layout, offset_to_hex(3, 3), 0.0);
        let player_back = hex_to_world(&layout, offset_to_hex(3, 5), 0.0);

        assert!(enemy_back.z < enemy_front.z, "enemy rows must advance downward toward center");
        assert!(enemy_front.z < 0.0, "enemy frontline must be above center z=0: got {}", enemy_front.z);
        assert!(player_front.z > 0.0, "player frontline must be below center z=0: got {}", player_front.z);
        assert!(player_back.z > player_front.z, "player backline must be closest to bottom of screen");

        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_z = f32::MAX;
        let mut max_z = f32::MIN;
        for h in all_board_hexes() {
            let p = hex_to_world(&layout, h, 0.0);
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_z = min_z.min(p.z);
            max_z = max_z.max(p.z);
            assert_eq!(world_to_hex(&layout, p), h, "world_to_hex roundtrip must match");
        }
        assert!((min_x + max_x).abs() < 0.05, "X not centered: {min_x}..{max_x}");
        assert!((min_z + max_z).abs() < 0.05, "Z not centered: {min_z}..{max_z}");
    }
}
