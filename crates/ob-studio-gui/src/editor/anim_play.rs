//! Play in World (the Browser's Animations chip): one world animation, a self-playing one or a shop door, played in
//! the World view. The parts move by their placements' transforms; nothing else of the region changes, and
//! stopping puts every part back where it stood. Only the placements' poses are set: the loops' and doors' own
//! state in the world stays as it was, so a second play starts the same.

use glam::Mat4;
use ob_assets::world::{WorldDoor, WorldLoop};
use ob_studio::browser::views::AnimKind;

use super::state::EditorState;

/// The frames a second the world animations play at (speed 1).
const FPS: f32 = 30.0;

/// An animation playing.
pub struct AnimPlay {
    pub kind: AnimKind,
    pub index: usize,
    /// The placements of its parts as they stood, put back by [`stop`].
    base: Vec<(usize, Mat4)>,
    /// The loop being stepped (a copy: the world's own is not touched).
    lp: Option<WorldLoop>,
    door: Option<WorldDoor>,
    /// Seconds played.
    time: f32,
}

/// Start playing animation `index` of `kind`. Err: why not (no such animation).
pub fn start(s: &mut EditorState, kind: AnimKind, index: usize) -> Result<(), String> {
    stop(s);
    let world = &s.session.world;
    let (lp, door) = match kind {
        AnimKind::Loop => (Some(world.loops.get(index).cloned().ok_or("This animation is not in the loaded region")?), None),
        AnimKind::Door => (None, Some(world.doors.get(index).cloned().ok_or("This animation is not in the loaded region")?)),
    };
    let parts: Vec<usize> = match (&lp, &door) {
        (Some(l), _) => l.pieces.iter().map(|p| p.placement).filter(|&p| p != usize::MAX).collect(),
        (_, Some(d)) => d.pieces.iter().map(|p| p.0).collect(),
        _ => vec![],
    };
    let base = parts.into_iter().filter_map(|p| Some((p, world.placements.get(p)?.transform))).collect();
    s.anim_play = Some(AnimPlay { kind, index, base, lp, door, time: 0.0 });
    s.session.world_changed = true;
    Ok(())
}

/// Stop: every part back where it stood.
pub fn stop(s: &mut EditorState) {
    if let Some(p) = s.anim_play.take() {
        for (i, t) in p.base {
            s.session.world.set_placement_transform(i, t);
        }
        s.session.world_changed = true;
    }
}

/// Whether an animation is playing (the frame is drawn again until it stops).
pub fn playing(s: &EditorState) -> bool {
    s.anim_play.is_some()
}

/// The animation playing, if one is.
pub fn which(s: &EditorState) -> Option<(AnimKind, usize)> {
    s.anim_play.as_ref().map(|p| (p.kind, p.index))
}

/// Play `dt` seconds on: the parts posed.
pub fn step(s: &mut EditorState, dt: f32) {
    let Some(p) = s.anim_play.as_mut() else { return };
    p.time += dt;
    let poses = match (&mut p.lp, &mut p.door) {
        (Some(l), _) => {
            let player = l.player;
            for piece in &mut l.pieces {
                piece.step(&player, dt);
            }
            s.session.world.loop_poses(l)
        }
        (_, Some(d)) => {
            // Open and close again: the frame runs 0 to the length and back.
            let len = d.state.length.max(1.0);
            let f = (p.time * FPS) % (2.0 * len);
            d.state.frame = if f <= len { f } else { 2.0 * len - f };
            s.session.world.door_poses(d)
        }
        _ => Vec::new(),
    };
    for (i, t) in poses {
        s.session.world.set_placement_transform(i, t);
    }
    s.session.world_changed = true;
}
