//! Stable camera transforms and map hit behavior.

use finallanding::state::play::PlayState;
use finallanding::ui::actions::Selection;
use finallanding::ui::camera::{point_center, WorldCamera};
use finallanding::ui::input::pick;
use finallanding::world::Tile;
use macroquad::prelude::vec2;

#[test]
fn camera_round_trips_and_zooms_about_the_pointer() {
    let mut camera = WorldCamera::looking_at(Tile::new(40, 30));
    let screen = vec2(700.0, 400.0);
    let world = camera.screen_to_world(screen);
    assert!((camera.world_to_screen(world) - screen).length() < 0.01);
    camera.zoom_at(1.5, screen);
    assert!(
        (camera.world_to_screen(world) - screen).length() < 0.01,
        "the point under the pointer stays put"
    );
    assert_eq!(
        camera.tile_at(camera.world_to_screen(world)),
        camera.tile_at(screen)
    );
}

#[test]
fn tapping_the_map_selects_what_is_under_the_pointer() {
    let sim = finallanding::sim::Sim::new(finallanding::colony::RunSetup {
        colony_name: "Test".into(),
        site: "verdant_basin".into(),
        difficulty: "standard".into(),
        seed: 12,
    });
    let mut play = PlayState::new(sim, false);
    let agent = play
        .sim
        .agents
        .iter()
        .find(|a| a.inside.is_none())
        .expect("someone outdoors");
    let (id, at) = (agent.id, point_center(agent.position));
    play.camera.target = at;
    let screen = play.camera.world_to_screen(at);
    assert_eq!(pick(&play, screen), Some(Selection::Agent(id)));
}
