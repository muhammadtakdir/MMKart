pub mod banners;
pub mod controls;
pub mod customizer;
pub mod hud;
pub mod keyboard;
pub mod loading;
pub mod lobby;
pub mod menu;

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

use crate::state::{AppState, MenuEntity, RaceSettings};
use crate::ui::keyboard::{
    despawn_onscreen_keyboard, handle_onscreen_keyboard, sync_onscreen_keyboard,
    OnScreenKeyboardRoot, VirtualKeyboardState,
};
use crate::ui::banners::{
    handle_banner_drag_and_drop, handle_banner_manager_actions, refresh_banner_manager_ui,
    setup_banner_manager,
};
use crate::ui::controls::{
    capture_control_rebind, handle_controls_actions, setup_controls_settings, update_controls_ui,
    RebindState,
};
use crate::ui::customizer::{
    handle_customizer_actions, setup_customizer, update_customizer_labels,
};
use crate::ui::hud::{
    cleanup_hud, handle_finish_actions, handle_hud_buttons, init_hud_touch_icons,
    setup_finish_overlay, setup_hud, update_hud, update_race_minimap, update_touch_controls,
    HudTouchIcons,
};
use crate::ui::loading::{
    cleanup_loading_screen, setup_loading_screen, update_loading_screen_ui,
};
use crate::ui::lobby::{
    handle_lobby_actions, handle_lobby_ip_typing, refresh_lobby_dynamic_lists, setup_lobby,
};
use crate::ui::menu::{
    handle_character_select_actions, handle_main_menu_actions, handle_player_name_typing,
    setup_character_select, setup_main_menu, update_character_select_labels,
};

pub const BG_PANEL: Color = Color::srgba(0.08, 0.09, 0.11, 0.92);
pub const BG_CARD: Color = Color::srgba(0.12, 0.14, 0.17, 0.96);
pub const BG_CONTROL: Color = Color::srgba(0.14, 0.16, 0.20, 1.0);
pub const BG_CONTROL_HOVER: Color = Color::srgba(0.19, 0.22, 0.27, 1.0);
pub const BORDER_HAIRLINE: Color = Color::srgba(0.96, 0.96, 0.97, 0.10);
pub const TEXT_PRIMARY: Color = Color::srgb(0.96, 0.96, 0.97);
pub const TEXT_SECONDARY: Color = Color::srgb(0.71, 0.74, 0.79);
pub const TEXT_MUTED: Color = Color::srgb(0.48, 0.52, 0.58);
pub const ACCENT_RED: Color = Color::srgb(0.88, 0.23, 0.21);
pub const ACCENT_RED_HOVER: Color = Color::srgb(0.94, 0.29, 0.27);
pub const SEMANTIC_AMBER: Color = Color::srgb(0.96, 0.62, 0.04);
pub const SEMANTIC_GREEN: Color = Color::srgb(0.13, 0.77, 0.37);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonTone {
    Primary,
    Secondary,
    Active,
}

#[derive(Component)]
pub struct ScrollablePanel;

#[derive(Component, Clone, Copy)]
pub enum ScrollStepBtn {
    Up,
    Down,
}

pub fn is_mobile_ui(settings: &RaceSettings) -> bool {
    cfg!(target_os = "android") || settings.touch_controls
}

#[derive(Resource, Default)]
pub struct PanelScrollState {
    pub active_touch_id: Option<u64>,
    pub last_touch_y: f32,
}

pub fn compute_clamped_scroll_y(
    current_y: f32,
    delta_y: f32,
    content_h: f32,
    viewport_h: f32,
    inverse_scale: f32,
) -> f32 {
    let max_y = ((content_h - viewport_h) * inverse_scale).max(0.0);
    (current_y + delta_y).clamp(0.0, max_y)
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RebindState>()
            .init_resource::<PanelScrollState>()
            .init_resource::<VirtualKeyboardState>()
            .init_resource::<HudTouchIcons>()
            .add_systems(Startup, init_hud_touch_icons)
            .add_systems(OnEnter(AppState::MainMenu), setup_main_menu)
            .add_systems(OnExit(AppState::MainMenu), cleanup_menu_entities)
            .add_systems(OnEnter(AppState::CharacterSelect), setup_character_select)
            .add_systems(OnExit(AppState::CharacterSelect), cleanup_menu_entities)
            .add_systems(OnEnter(AppState::Customizer), setup_customizer)
            .add_systems(OnExit(AppState::Customizer), cleanup_menu_entities)
            .add_systems(OnEnter(AppState::ControlsSettings), setup_controls_settings)
            .add_systems(OnExit(AppState::ControlsSettings), cleanup_menu_entities)
            .add_systems(OnEnter(AppState::BannerManager), setup_banner_manager)
            .add_systems(OnExit(AppState::BannerManager), cleanup_menu_entities)
            .add_systems(OnEnter(AppState::LanLobby), setup_lobby)
            .add_systems(OnExit(AppState::LanLobby), cleanup_menu_entities)
            .add_systems(OnEnter(AppState::LoadingTrack), setup_loading_screen)
            .add_systems(OnExit(AppState::LoadingTrack), cleanup_loading_screen)
            .add_systems(OnEnter(AppState::Racing), setup_hud)
            .add_systems(OnExit(AppState::Racing), cleanup_hud)
            .add_systems(OnEnter(AppState::RaceFinished), setup_finish_overlay)
            .add_systems(OnExit(AppState::RaceFinished), cleanup_menu_entities)
            .add_systems(
                Update,
                (
                    style_button_interactions,
                    handle_scrollable_panels,
                    sync_onscreen_keyboard,
                    handle_onscreen_keyboard,
                ),
            )
            .add_systems(
                Update,
                handle_main_menu_actions.run_if(in_state(AppState::MainMenu)),
            )
            .add_systems(
                Update,
                (
                    handle_character_select_actions,
                    handle_player_name_typing,
                    update_character_select_labels,
                )
                    .run_if(in_state(AppState::CharacterSelect)),
            )
            .add_systems(
                Update,
                (handle_customizer_actions, update_customizer_labels)
                    .run_if(in_state(AppState::Customizer)),
            )
            .add_systems(
                Update,
                (
                    handle_controls_actions,
                    capture_control_rebind,
                    update_controls_ui,
                )
                    .run_if(in_state(AppState::ControlsSettings)),
            )
            .add_systems(
                Update,
                (
                    handle_banner_manager_actions,
                    handle_banner_drag_and_drop,
                    refresh_banner_manager_ui,
                )
                    .run_if(in_state(AppState::BannerManager)),
            )
            .add_systems(
                Update,
                (
                    handle_lobby_actions,
                    handle_lobby_ip_typing,
                    refresh_lobby_dynamic_lists,
                )
                    .run_if(in_state(AppState::LanLobby)),
            )
            .add_systems(
                Update,
                update_loading_screen_ui.run_if(in_state(AppState::LoadingTrack)),
            )
            .add_systems(
                Update,
                (
                    update_hud,
                    update_race_minimap,
                    handle_hud_buttons,
                    update_touch_controls,
                )
                    .run_if(in_state(AppState::Racing)),
            )
            .add_systems(
                Update,
                handle_finish_actions.run_if(in_state(AppState::RaceFinished)),
            );
    }
}

pub fn cleanup_menu_entities(
    mut commands: Commands,
    mut scroll_state: ResMut<PanelScrollState>,
    mut kb_state: ResMut<VirtualKeyboardState>,
    kb_roots: Query<Entity, With<OnScreenKeyboardRoot>>,
    query: Query<Entity, With<MenuEntity>>,
) {
    scroll_state.active_touch_id = None;
    despawn_onscreen_keyboard(&mut commands, &mut kb_state, &kb_roots);
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

pub fn spawn_scrollable_panel(
    parent: &mut ChildSpawnerCommands,
    width: Val,
    max_width: Val,
    padding: f32,
    row_gap: f32,
    full_screen: bool,
    show_scroll_rail: bool,
    build_contents: impl FnOnce(&mut ChildSpawnerCommands),
) {
    if show_scroll_rail {
        let mut row_node = Node {
            width: if full_screen { Val::Percent(100.0) } else { width },
            max_width: if full_screen { Val::Percent(100.0) } else { max_width },
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            align_items: AlignItems::Stretch,
            ..default()
        };
        if full_screen {
            row_node.max_width = Val::Percent(100.0);
        }
        parent
            .spawn(row_node)
            .with_children(|row| {
                row.spawn((
                    ScrollablePanel,
                    ScrollPosition::default(),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        height: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(padding)),
                        flex_direction: FlexDirection::Column,
                        overflow: Overflow::scroll_y(),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(if full_screen {
                        Color::srgb(0.08, 0.09, 0.11)
                    } else {
                        BG_PANEL
                    }),
                    BorderColor(BORDER_HAIRLINE),
                    BorderRadius::all(Val::Px(12.0)),
                ))
                .with_children(|scroller| {
                    scroller
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::bottom(Val::Px(12.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(row_gap),
                            flex_shrink: 0.0,
                            ..default()
                        })
                        .with_children(build_contents);
                });

                // Slim vertical scroll rail with Up / Down tap buttons for easy mobile scrolling
                row.spawn(Node {
                    width: Val::Px(42.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|rail| {
                    for (label, step_btn) in [("^", ScrollStepBtn::Up), ("v", ScrollStepBtn::Down)]
                    {
                        rail.spawn((
                            Button,
                            ButtonTone::Secondary,
                            step_btn,
                            Node {
                                width: Val::Percent(100.0),
                                flex_grow: 1.0,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(BG_CONTROL),
                            BorderColor(BORDER_HAIRLINE),
                            BorderRadius::all(Val::Px(10.0)),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(label),
                                TextFont {
                                    font_size: 20.0,
                                    ..default()
                                },
                                TextColor(TEXT_PRIMARY),
                            ));
                        });
                    }
                });
            });
        return;
    }

    parent
        .spawn((
            ScrollablePanel,
            ScrollPosition::default(),
            Node {
                width,
                max_width,
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(padding)),
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(BG_PANEL),
            BorderColor(BORDER_HAIRLINE),
            BorderRadius::all(Val::Px(12.0)),
        ))
        .with_children(|scroller| {
            scroller
                .spawn(Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::bottom(Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(row_gap),
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(build_contents);
        });
}

pub fn handle_scrollable_panels(
    mut wheel_events: EventReader<MouseWheel>,
    touches: Res<Touches>,
    step_btns: Query<(&Interaction, &ScrollStepBtn), (Changed<Interaction>, With<Button>)>,
    mut scroll_state: ResMut<PanelScrollState>,
    mut panels: Query<(&mut ScrollPosition, &ComputedNode), With<ScrollablePanel>>,
) {
    let mut step_delta = 0.0_f32;
    for (interaction, btn) in &step_btns {
        if *interaction == Interaction::Pressed {
            step_delta += match btn {
                ScrollStepBtn::Up => -120.0,
                ScrollStepBtn::Down => 120.0,
            };
        }
    }

    let mut wheel_delta_y = step_delta;
    for ev in wheel_events.read() {
        wheel_delta_y += match ev.unit {
            MouseScrollUnit::Line => -ev.y * 30.0,
            MouseScrollUnit::Pixel => -ev.y,
        };
    }

    if wheel_delta_y.abs() > 0.01 {
        for (mut scroll, computed) in &mut panels {
            scroll.offset_y = compute_clamped_scroll_y(
                scroll.offset_y,
                wheel_delta_y,
                computed.content_size().y,
                computed.size().y,
                computed.inverse_scale_factor(),
            );
        }
    }

    if panels.is_empty() {
        scroll_state.active_touch_id = None;
        return;
    }

    // Track finger swipe vertically anywhere on screen (including open 3D preview area)
    if scroll_state.active_touch_id.is_none() && step_delta.abs() < 0.01 {
        if let Some(t) = touches.iter_just_pressed().next() {
            scroll_state.active_touch_id = Some(t.id());
            scroll_state.last_touch_y = t.position().y;
        }
    }

    if let Some(tid) = scroll_state.active_touch_id {
        if let Some(t) = touches.get_pressed(tid) {
            let pos = t.position();
            let dy = pos.y - scroll_state.last_touch_y;
            if dy.abs() > 2.5 {
                scroll_state.last_touch_y = pos.y;
                // Finger swiping up (dy < 0) scrolls content downward (offset_y increases)
                for (mut scroll, computed) in &mut panels {
                    scroll.offset_y = compute_clamped_scroll_y(
                        scroll.offset_y,
                        -dy,
                        computed.content_size().y,
                        computed.size().y,
                        computed.inverse_scale_factor(),
                    );
                }
            }
        } else {
            scroll_state.active_touch_id = None;
        }
    }
}

fn style_button_interactions(
    mut query: Query<
        (&Interaction, &ButtonTone, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
) {
    for (interaction, tone, mut bg) in &mut query {
        *bg = match (tone, interaction) {
            (ButtonTone::Primary, Interaction::Hovered) => BackgroundColor(ACCENT_RED_HOVER),
            (ButtonTone::Primary, _) => BackgroundColor(ACCENT_RED),
            (ButtonTone::Active, _) => BackgroundColor(ACCENT_RED),
            (ButtonTone::Secondary, Interaction::Hovered) => BackgroundColor(BG_CONTROL_HOVER),
            (ButtonTone::Secondary, Interaction::Pressed) => BackgroundColor(ACCENT_RED),
            (ButtonTone::Secondary, Interaction::None) => BackgroundColor(BG_CONTROL),
        };
    }
}

pub fn spawn_styled_button<M: Component>(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    tone: ButtonTone,
    marker: M,
) -> Entity {
    let initial_bg = match tone {
        ButtonTone::Primary | ButtonTone::Active => ACCENT_RED,
        ButtonTone::Secondary => BG_CONTROL,
    };

    parent
        .spawn((
            Button,
            tone,
            marker,
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(40.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(initial_bg),
            BorderColor(BORDER_HAIRLINE),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(TEXT_PRIMARY),
            ));
        })
        .id()
}

pub fn spawn_compact_button<M: Component>(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    tone: ButtonTone,
    marker: M,
) -> Entity {
    let initial_bg = match tone {
        ButtonTone::Primary | ButtonTone::Active => ACCENT_RED,
        ButtonTone::Secondary => BG_CONTROL,
    };

    parent
        .spawn((
            Button,
            tone,
            marker,
            Node {
                min_height: Val::Px(36.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(initial_bg),
            BorderColor(BORDER_HAIRLINE),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(TEXT_PRIMARY),
            ));
        })
        .id()
}

pub fn spawn_section_title(parent: &mut ChildSpawnerCommands, title: &str) {
    parent.spawn((
        Text::new(title),
        TextFont {
            font_size: 13.0,
            ..default()
        },
        TextColor(TEXT_MUTED),
        Node {
            margin: UiRect::top(Val::Px(8.0)),
            ..default()
        },
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_update_systems_have_no_query_conflicts() {
        let mut world = World::new();
        let mut schedule = Schedule::default();
        schedule.add_systems((
            update_customizer_labels,
            update_controls_ui,
            refresh_banner_manager_ui,
            refresh_lobby_dynamic_lists,
            update_loading_screen_ui,
            update_hud,
            update_race_minimap,
            update_touch_controls,
            update_character_select_labels,
        ));
        schedule.initialize(&mut world).expect("UI systems should have disjoint queries");
    }

    #[test]
    fn scroll_y_clamps_to_overflow_bounds() {
        assert_eq!(compute_clamped_scroll_y(0.0, 40.0, 640.0, 360.0, 1.0), 40.0);
        assert_eq!(compute_clamped_scroll_y(250.0, 90.0, 640.0, 360.0, 1.0), 280.0);
        assert_eq!(compute_clamped_scroll_y(15.0, -50.0, 640.0, 360.0, 1.0), 0.0);
        assert_eq!(compute_clamped_scroll_y(0.0, 40.0, 300.0, 400.0, 1.0), 0.0);
    }
}
