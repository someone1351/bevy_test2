use bevy::app::PostUpdate;
// use bevy::app::PostUpdate;
use bevy::ecs::prelude::*;
// use bevy::render;

use super::components::*;
use super::systems::*;

// use super::render;

#[derive(Default)]
pub struct MyTextPlugin;

impl bevy::app::Plugin for MyTextPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app
            .add_systems(
                PostUpdate,
                (
                    bevy::text::detect_text_needs_rerender::<MyText>,
                    my_text_update_system
                ).chain()
                    .after(bevy::text::remove_dropped_font_atlas_sets)
                    // .after(bevy::camera::CameraUpdateSystems)
                    // .after(bevy::app::AnimationSystems)
                    // calculate_bounds_text2d.in_set(VisibilitySystems::CalculateBounds),
                ,

            )
        ;

    }
}