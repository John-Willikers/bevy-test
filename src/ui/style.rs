//! The shared look: colours, panels, labels and buttons.

use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::{InteractionDisabled, Pressed, UiSystems},
    ui_widgets::Button,
    window::PrimaryWindow,
};

use super::layer;
use crate::core::GameState;

/// Panel background.
pub const CREAM: Color = Color::srgb(1.0, 0.97, 0.90);
/// Panel edges and the empty part of bars.
pub const SAND: Color = Color::srgb(0.93, 0.85, 0.74);
/// Buttons, the filled part of bars and other accents.
pub const PEACH: Color = Color::srgb(0.98, 0.78, 0.60);
const PEACH_HOVERED: Color = Color::srgb(1.0, 0.86, 0.72);
const PEACH_PRESSED: Color = Color::srgb(0.92, 0.68, 0.49);
pub const GOLD: Color = Color::srgb(0.99, 0.82, 0.36);
/// Main text. Readable on every pastel in the game.
pub const INK: Color = Color::srgb(0.32, 0.22, 0.18);
/// Less important text, on cream only.
pub const SOFT_INK: Color = Color::srgb(0.45, 0.34, 0.28);

/// The window size the UI is laid out for; other sizes scale it.
const DESIGN_SIZE: Vec2 = Vec2::new(1280.0, 720.0);
const SHADOW_ALPHA: f32 = 0.22;

pub struct StylePlugin;

impl Plugin for StylePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiScale>()
            .add_systems(PreUpdate, scale_ui_to_window)
            .add_systems(
                PostUpdate,
                (color_buttons, apply_opacity).before(UiSystems::Prepare),
            );
    }
}

/// A dimmed full-screen backdrop that centres its children and lives as long
/// as the state. It keeps clicks from reaching the display below it.
pub fn overlay(state: GameState) -> impl Bundle {
    (
        DespawnOnExit(state),
        GlobalZIndex(layer::MENU),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(INK.with_alpha(0.4)),
    )
}

/// A panel for menus and other screens: large, with its content in a centred
/// column.
pub fn screen_panel() -> impl Bundle {
    panel(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(16),
        padding: UiRect::axes(px(48), px(34)),
        ..default()
    })
}

/// A rounded cream panel. Set the layout in `node`; its border and corners
/// are filled in here, and so is its padding unless it has one.
pub fn panel(node: Node) -> impl Bundle {
    let padding = if node.padding == UiRect::DEFAULT {
        UiRect::axes(px(16), px(12))
    } else {
        node.padding
    };
    (
        Node {
            padding,
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(18)),
            ..node
        },
        BackgroundColor(CREAM),
        BorderColor::all(SAND),
        soft_shadow(1.0),
    )
}

pub fn soft_shadow(opacity: f32) -> BoxShadow {
    let color = INK.with_alpha(SHADOW_ALPHA * opacity);
    BoxShadow::new(color, px(0), px(4), px(0), px(10))
}

/// One line of text.
pub fn label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(size),
        TextColor(color),
        TextLayout::no_wrap(),
    )
}

/// A rounded button. Add an observer for `Activate` to react to it, and
/// `InteractionDisabled` to turn it off.
pub fn button(text: impl Into<String>) -> impl Bundle {
    (
        Button,
        StyledButton,
        Hovered::default(),
        Node {
            min_width: px(260),
            padding: UiRect::axes(px(28), px(12)),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::MAX,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(PEACH),
        BorderColor::all(PEACH_PRESSED),
        children![(label(text, 24.0, INK), Pickable::IGNORE)],
    )
}

/// A round spot of colour, such as a department's.
pub fn swatch(color: Color, size: f32) -> impl Bundle {
    (
        Node {
            width: px(size),
            height: px(size),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(color),
        BorderColor::all(SOFT_INK.with_alpha(0.35)),
    )
}

/// A rounded bar, empty at first. `fill` marks the filled part, whose width
/// shows the value in percent.
pub fn bar(width: Val, height: f32, color: Color, fill: impl Bundle) -> impl Bundle {
    (
        Node {
            width,
            height: px(height),
            border_radius: BorderRadius::MAX,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(SAND),
        children![(
            fill,
            Node {
                width: percent(0),
                height: percent(100),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(color),
        )],
    )
}

/// One line of text on a rounded background that can fade. It starts out
/// invisible: change its [`Opacity`].
pub fn bubble(text: impl Into<String>, size: f32, background: Color) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(22), px(9)),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(background.with_alpha(0.0)),
        BorderColor::all(CREAM.with_alpha(0.0)),
        soft_shadow(0.0),
        label(text, size, INK.with_alpha(0.0)),
        Opacity(0.0),
        Pickable::IGNORE,
    )
}

/// How solid a [`bubble`] is, from 0 to 1.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Opacity(pub f32);

type Fading = (
    &'static Opacity,
    &'static mut BackgroundColor,
    &'static mut BorderColor,
    &'static mut BoxShadow,
    &'static mut TextColor,
);

fn apply_opacity(mut bubbles: Query<Fading, Changed<Opacity>>) {
    for (&Opacity(opacity), mut background, mut border, mut shadow, mut text) in &mut bubbles {
        background.0.set_alpha(opacity);
        *border = BorderColor::all(border.top.with_alpha(opacity));
        *shadow = soft_shadow(opacity);
        text.0.set_alpha(opacity);
    }
}

/// Marks buttons that [`color_buttons`] styles.
#[derive(Component)]
struct StyledButton;

type ButtonState = (
    &'static Hovered,
    Has<Pressed>,
    Has<InteractionDisabled>,
    &'static mut BackgroundColor,
);

fn color_buttons(mut buttons: Query<ButtonState, With<StyledButton>>) {
    for (hovered, pressed, disabled, mut background) in &mut buttons {
        let color = match (disabled, pressed, hovered.get()) {
            (true, ..) => SAND,
            (_, true, _) => PEACH_PRESSED,
            (_, _, true) => PEACH_HOVERED,
            _ => PEACH,
        };
        background.set_if_neq(BackgroundColor(color));
    }
}

fn scale_ui_to_window(windows: Query<&Window, With<PrimaryWindow>>, mut ui_scale: ResMut<UiScale>) {
    let Ok(window) = windows.single() else {
        return;
    };
    let scale = scale_for(window.size());
    if ui_scale.0 != scale {
        ui_scale.0 = scale;
    }
}

/// The scale at which the whole layout fits a window of this size.
fn scale_for(window: Vec2) -> f32 {
    // A minimised window has no size, and the scale must not be 0.
    (window / DESIGN_SIZE).min_element().max(0.25)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_fits_every_window_shape() {
        assert_eq!(scale_for(Vec2::new(1280.0, 720.0)), 1.0);
        assert_eq!(scale_for(Vec2::new(2560.0, 1440.0)), 2.0);
        // Wide and narrow windows are limited by their smaller side.
        assert_eq!(scale_for(Vec2::new(3440.0, 1440.0)), 2.0);
        assert_eq!(scale_for(Vec2::new(1280.0, 1440.0)), 1.0);
        assert!(scale_for(Vec2::ZERO) > 0.0);
    }
}
