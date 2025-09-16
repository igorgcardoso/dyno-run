use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, animate_sprite)
        .run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.spawn(Camera2d);

    let mut transform = Transform::from_xyz(0.0, -270.0, 0.0);
    transform.scale = Vec3::new(50.0, 20.0, 1.0);

    commands.spawn((
        Sprite {
            image: asset_server.load("platforms.png"),
            ..Default::default()
        },
        transform,
    ));

    let dino_texture = asset_server.load("knight_run.png");
    let layout = TextureAtlasLayout::from_grid(UVec2::new(32, 32), 8, 2, None, None);
    let texture_atlas_layout_handle = texture_atlas_layouts.add(layout);

    commands.spawn((
        Player,
        Velocity(Vec2::ZERO),
        Sprite::from_atlas_image(
            dino_texture,
            TextureAtlas {
                layout: texture_atlas_layout_handle,
                index: 0,
            },
        ),
        Transform::from_scale(Vec3::splat(6.0)),
        AnimationTimer(Timer::from_seconds(0.1, TimerMode::Repeating)),
    ));
}

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Velocity(Vec2);

#[derive(Component)]
struct AnimationTimer(Timer);

fn animate_sprite(time: Res<Time>, mut query: Query<(&mut AnimationTimer, &mut Sprite)>) {
    for (mut timer, mut sprite) in &mut query {
        timer.0.tick(time.delta());
        if timer.0.just_finished() {
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = (atlas.index + 1) % 16;
            }
        }
    }
}

fn player_jump(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<&mut Velocity, With<Player>>,
) {
    if keyboard_input.just_pressed(KeyCode::Space) {
        if let Ok(mut velocity) = player_query.single_mut() {
            velocity.0.y = 500.0;
        }
    }
}
