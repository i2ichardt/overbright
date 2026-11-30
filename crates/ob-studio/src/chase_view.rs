//! What a recorded run's chase view needs of the game's in-race camera: the view the game starts on and a car with
//! only what the camera reads.

use std::path::Path;

use ob_sim::chase::VIEW_ORDER;

/// The player setting's default view (Far: setting 3 → kind 0).
pub const DEFAULT_KIND: u16 = VIEW_ORDER[3];

/// The car `name`'s type and collision hull, no models or textures.
pub fn physics_car(game_root: &Path, name: &str) -> anyhow::Result<ob_assets::car::Car> {
    ob_assets::car::Car::load_physics(game_root, name, &[], &|_| false, None)
}
