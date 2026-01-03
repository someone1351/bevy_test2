mod my_text;

use bevy::{platform::collections::HashSet, prelude::*, text::TextLayoutInfo};

use my_text::*;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, MyTextPlugin))
        .add_systems(Startup, (setup,))
        .add_systems(Update, (text_update_system, atlas_display_system).chain())
        .run();
}

#[derive(Component)]
struct TextMarkerMarker;

#[derive(Component)]
struct DisplayAtlasMarker;


fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    //init camera
    commands.spawn(Camera2d);

    //init text
    commands.spawn((
        TextMarkerMarker,
        // Text::new("aaa"),
        MyText::new("aaa"),
        TextFont {font: asset_server.load("fonts/FiraMono-Medium.ttf"),font_size: 42.0, ..Default::default()},
        TextColor(Color::linear_rgb(1.0, 0.2, 0.2)),
    ));

    // commands.spawn((
    //     Text::new("qqq"),
    //     TextFont {font: asset_server.load("fonts/FiraMono-Medium.ttf"),font_size: 22.0, ..Default::default()},
    //     TextColor(Color::linear_rgb(0.2, 1.0, 0.2)),
    // ));

    //init texture atlas display
    commands.spawn((
        DisplayAtlasMarker,
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Row, // Stack children vertically
            align_items: AlignItems::Center, // Center horizontally
            justify_content: JustifyContent::Center, // Center vertically
            row_gap: Val::Px(12.0),
            column_gap: Val::Px(12.0),
            ..Default::default()
        },
    ));
}



fn text_update_system(
    // mut text_marker_query: Query<&mut MyText, With<TextMarkerMarker>>,
    mut text_marker_query: Query<Entity, With<TextMarkerMarker>>,
    mut text_changed:Local<usize>,
    mut commands: Commands,
) {
    if let Ok(entity)=text_marker_query.single() {
        if *text_changed==90 {
            commands.queue(move|world: &mut World|{
                world.entity_mut(entity).get_mut::<MyText>().unwrap().0="aba".into();
            });
        }
        if *text_changed<100 {
            *text_changed+=1;
        }
    }
    // if let Ok(mut text)=text_marker_query.single_mut() {
    //     if *text_changed==0 {
    //         text.0="aba".into();
    //         *text_changed+=1;
    //     }
    //     // else if *text_changed==1 {
    //     //     text.0="aca".into();
    //     //    *text_changed+=1;
    //     // }
    //     // else {
    //     //     text.0="aca".to_string();
    //     //     text.0.push_str("ac".repeat(*text_changed).as_str());
    //     //    *text_changed+=1;
    //     // }
    //     // println!("text is {:?}",text.0);
    // }
}


fn atlas_display_system(
    display_atlas_query: Query< Entity,With<DisplayAtlasMarker>>,
    // display_atlas_children_query: Query< &Children,With<DisplayAtlasComponent>>,
    text_layout_info_query: Query<&TextLayoutInfo>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,

) {
    if let Ok(root_entity)=display_atlas_query.single() {
        let mut handles=HashSet::new();

        //
        for text_layout_info in text_layout_info_query.iter() {
            for text_glyph in text_layout_info.glyphs.iter() {
                if let Some(handle) = images.get_strong_handle(text_glyph.atlas_info.texture.clone()) {
                    handles.insert(handle);
                }
            }
        }

        // println!("h {},c {}",handles.len(),display_atlas_children_query.single().map(|x|x.len()).unwrap_or_default());

        //
        commands.entity(root_entity).despawn_children();

        //
        commands.entity(root_entity).with_children(|parent|{
            for handle in handles {
                parent.spawn((
                    Node {width:Val::Percent(25.0),height:Val::Percent(25.0),..Default::default()},
                    ImageNode { image: handle, color: Color::linear_rgba(1.0,1.0,1.0,0.5), ..Default::default() },
                    BackgroundColor(Color::linear_rgba(0.4,0.4,0.4,0.5))
                ));
            }
        });
    }
}


