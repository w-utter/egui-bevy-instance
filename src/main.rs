use bevy::{
    log::{Level, LogPlugin},
    prelude::*,
};

use bevy_egui::{
    EguiContextSettings, EguiContexts, EguiPlugin, EguiPrimaryContextPass, EguiStartupSet,
    EguiTextureHandle,
};

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
enum BevyState {
    #[default]
    Paused,
    Running,
}

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::BLACK))
        .init_resource::<UiState>()
        .add_plugins(
            DefaultPlugins
                .set(LogPlugin {
                    filter: "warn,ui=info".to_string(),
                    level: Level::INFO,
                    ..Default::default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        // You may want this set to `true` if you need virtual keyboard work in mobile browsers.
                        prevent_default_event_handling: false,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .init_state::<BevyState>()
        .add_plugins(EguiPlugin::default())
        .add_systems(
            PreStartup,
            setup_camera_system.before(EguiStartupSet::InitContexts),
        )
        .add_systems(
            Startup,
            (configure_rendering, configure_visuals_system),
        )
        .add_systems(Update, rotator_system.run_if(in_state(BevyState::Running)))
        .add_systems(
            EguiPrimaryContextPass,
            (ui_example_system, update_ui_scale_factor_system),
        )
        .run();
}

fn setup_camera_system(mut commands: Commands) {
    commands.spawn(Camera2d);
}

#[derive(Default, Resource)]
struct UiState {
    // add state here
}

fn configure_visuals_system(mut contexts: EguiContexts) -> Result {
    contexts.ctx_mut()?.set_visuals(egui::Visuals {
        window_corner_radius: 0.0.into(),
        ..Default::default()
    });
    Ok(())
}

fn update_ui_scale_factor_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut toggle_scale_factor: Local<Option<bool>>,
    egui_context: Single<(&mut EguiContextSettings, &Camera)>,
) {
    let (mut egui_settings, camera) = egui_context.into_inner();
    if keyboard_input.just_pressed(KeyCode::Slash) || toggle_scale_factor.is_none() {
        *toggle_scale_factor = Some(!toggle_scale_factor.unwrap_or(true));

        let scale_factor = if toggle_scale_factor.unwrap() {
            1.0
        } else {
            1.0 / camera.target_scaling_factor().unwrap_or(1.0)
        };
        egui_settings.scale_factor = scale_factor;
    }
}

fn ui_example_system(
    mut image_assets: ResMut<Assets<Image>>,
    mut contexts: EguiContexts,
    cube_preview_image: Res<CubePreviewImage>,
    bevy_state: Res<State<BevyState>>,
    mut next_bevy_state: ResMut<NextState<BevyState>>
) -> Result {
    let cube_preview_texture_id = contexts.image_id(&**cube_preview_image).unwrap();

    let ctx = contexts.ctx_mut()?;

    egui::SidePanel::left("side_panel")
        .default_width(200.0)
        .show(ctx, |ui| {
            ui.heading("Side Panel");
            let mut enabled = matches!(bevy_state.get(), BevyState::Running);

            ui.checkbox(&mut enabled, "Enable bevy");

            let state = if enabled {
                BevyState::Running
            } else {
                BevyState::Paused
            };
            next_bevy_state.set(state);

            ui.allocate_space(egui::Vec2::new(1.0, 100.0));
        });

    egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
        // The top panel is often a good place for a menu bar:
        egui::MenuBar::new().ui(ui, |ui| {
            egui::containers::menu::MenuButton::new("Something").ui(ui, |ui| {
                if ui.button("Something else").clicked() {
                }
            });
        });
    });

    egui::CentralPanel::default().show(ctx, |ui| {
        let egui::Vec2 {x,y} = ui.available_size();
        if let Some(texture) = image_assets.get_mut(cube_preview_image.0.id()) {
            let size = bevy::render::render_resource::Extent3d {
                width: x.ceil() as _,
                height: y.ceil() as _,
                ..default()
            };

            texture.resize(size);
        }

        ui.centered_and_justified(|ui| {
            ui.image(egui::load::SizedTexture::new(
                cube_preview_texture_id,
                egui::vec2((x / 2.).floor(), (y / 2.).floor()),
            ));
        })
    });

    Ok(())
}

use bevy_egui::{EguiUserTextures, EguiGlobalSettings};

#[derive(Deref, Resource)]
struct CubePreviewImage(Handle<Image>);

#[derive(Component)]
struct PreviewPassCube;

#[derive(Component)]
struct MainPassCube;

fn configure_rendering(
    mut egui_user_textures: ResMut<EguiUserTextures>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut egui_global_settings: ResMut<EguiGlobalSettings>,
) {
    egui_global_settings.auto_create_primary_context = false;

    use bevy::render::render_resource::{Extent3d, TextureDescriptor, TextureUsages, TextureDimension, TextureFormat};

    let size = Extent3d {
        width: 512,
        height: 512,
        ..default()
    };

    // This is the texture that will be rendered to.
    let mut image = Image {
        texture_descriptor: TextureDescriptor {
            label: None,
            size,
            dimension: TextureDimension::D2,
            format: TextureFormat::Bgra8UnormSrgb,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        },
        ..default()
    };

    // fill image.data with zeroes
    image.resize(size);
    
    let image_handle = images.add(image);
    egui_user_textures.add_image(EguiTextureHandle::Strong(image_handle.clone()));
    commands.insert_resource(CubePreviewImage(image_handle.clone()));

    let cube_handle = meshes.add(Cuboid::new(4.0, 4.0, 4.0));
    let default_material = StandardMaterial {
        base_color: Color::srgb(0.8, 0.7, 0.6),
        reflectance: 0.02,
        unlit: false,
        ..default()
    };
    let preview_material_handle = materials.add(default_material.clone());

    use bevy::camera::visibility::RenderLayers;
    use bevy::camera::RenderTarget;

    let preview_pass_layer = RenderLayers::layer(1);

    // The cube that will be rendered to the texture.
    commands
        .spawn((
            Mesh3d(cube_handle),
            MeshMaterial3d(preview_material_handle),
            Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
        ))
        .insert(PreviewPassCube)
        .insert(preview_pass_layer.clone());

    // The same light is reused for both passes,
    // you can specify different lights for preview and main pass by setting appropriate RenderLayers.
    commands
        .spawn((
            PointLight::default(),
            Transform::from_translation(Vec3::new(0.0, 0.0, 10.0)),
        ))
        .insert(RenderLayers::default().with(1));

    commands
        .spawn((
            Camera3d::default(),
            Camera {
                // render before the "main pass" camera
                order: -1,
                target: RenderTarget::Image(image_handle.into()),
                clear_color: ClearColorConfig::Custom(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                ..default()
            },
            Transform::from_translation(Vec3::new(0.0, 0.0, 15.0))
                //.looking_at(Vec3::default(), Vec3::Y),
        ))
        .insert(preview_pass_layer);

    let cube_size = 4.0;
    let cube_handle = meshes.add(Cuboid::new(cube_size, cube_size, cube_size));

    let main_material_handle = materials.add(default_material);

    // Main pass cube.
    commands
        .spawn((
            Mesh3d(cube_handle),
            MeshMaterial3d(main_material_handle),
            Transform {
                translation: Vec3::new(0.0, 0.0, 1.5),
                rotation: Quat::from_rotation_x(-std::f32::consts::PI / 4.0),
                ..default()
            },
        ))
        .insert(MainPassCube);
}

fn rotator_system(
    time: Res<Time>,
    mut query: Query<&mut Transform, Or<(With<PreviewPassCube>, With<MainPassCube>)>>,
) {
    for mut transform in &mut query {
        transform.rotate_x(1.5 * time.delta_secs());
        transform.rotate_z(1.3 * time.delta_secs());
    }
}
