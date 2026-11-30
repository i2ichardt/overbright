//! The ghost's car in the window's car pass (`enh::ghost`): the car renderer's own draw with its screen-door
//! share, queued after the race's cars. It reads the ghost and writes only its own renderer, so the race's cars,
//! the traffic and the state they hash are as without it.

use super::cars::SceneGame;
use crate::*;
use nfsu2::tools::map::sim::format::Wheels;

/// The wheels as the car renderer takes them: the recorded steer, roll and lift, the front wheels' and brakes'
/// x-turn from the look.
pub(crate) fn wheel_poses(wheels: Option<&Wheels>, camber: f32) -> [nfsu2::car::WheelPose; 4] {
    std::array::from_fn(|i| match wheels {
        Some(w) => nfsu2::car::WheelPose {
            lift: w.lift[i],
            steer: if i < 2 { w.steer[i] } else { 0.0 },
            roll: w.roll[i],
            tilt: camber,
            brake_tilt: camber,
            ..Default::default()
        },
        None => nfsu2::car::WheelPose { tilt: camber, brake_tilt: camber, ..Default::default() },
    })
}

/// Queue the ghost into `batch` when the run shows one this frame; whether it did.
#[allow(clippy::too_many_arguments)]
pub(crate) fn queue(
    g: &SceneGame<'_>,
    slot: &mut Option<CarRenderer>,
    gpu: &nfsu2::render::Gpu,
    format: wgpu::TextureFormat,
    batch: &mut nfsu2::render::car::CarBatch,
    cam: &nfsu2::render::camera::Camera,
    aspect: f32,
    lights: &nfsu2::render::car::lighting_world::WorldLights,
    settings: &options::Settings,
    env: Option<&wgpu::TextureView>,
    opts: &nfsu2::render::RenderOptions,
) -> bool {
    let Some(ghost) = g.ghost.filter(|_| matches!(g.mode, Mode::Race(_) | Mode::Explore)) else { return false };
    let Some(pose) = ghost.ghost.pose_at(g.poses.alpha) else { return false };
    let transform = nfsu2::tools::map::sim::ghost::Ghost::transform(&pose);
    let cr = slot.get_or_insert_with(|| CarRenderer::new(gpu, &ghost.car, format, opts));
    if let Some(env) = env {
        cr.set_world_environment(gpu, env);
    }
    cr.set_lod(car_lod(cam, settings, pose.position, LodDraw::InGame, opts));
    cr.set_presence(crate::enh::ghost::SHARE);
    let vp = cam.view_projection_depth(aspect, opts.reversed_z);
    cr.queue(gpu, batch, vp, cam.view(), &lights.car(transform), transform, &wheel_poses(pose.wheels.as_ref(), ghost.car.camber), opts);
    true
}
