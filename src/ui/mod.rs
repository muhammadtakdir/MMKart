pub mod banners;
pub mod controls;
pub mod customizer;
pub mod hud;
pub mod loading;
pub mod lobby;
pub mod menu;

use bevy::prelude::*;

use crate::state::{AppState, MenuEntity};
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
    cleanup_hud, handle_finish_actions, handle_hud_buttons, init_touch_wheel_texture,
    setup_finish_overlay, setup_hud, update_hud, update_touch_controls, TouchWheelTexture,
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

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RebindState>()
            .init_resource::<TouchWheelTexture>()
            .add_systems(Startup, init_touch_wheel_texture)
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
            .add_systems(Update, style_button_interactions)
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
                (update_hud, handle_hud_buttons, update_touch_controls)
                    .run_if(in_state(AppState::Racing)),
            )
            .add_systems(
                Update,
                handle_finish_actions.run_if(in_state(AppState::RaceFinished)),
            );
    }
}

pub fn cleanup_menu_entities(mut commands: Commands, query: Query<Entity, With<MenuEntity>>) {
    for entity in &query {
        commands.entity(entity).despawn();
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
            update_touch_controls,
            update_character_select_labels,
        ));
        schedule.initialize(&mut world).expect("UI systems should have disjoint queries");
    }
}
