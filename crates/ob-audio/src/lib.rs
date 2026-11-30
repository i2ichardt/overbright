//! Overbright's audio layer (ARCHITECTURE.md "Layers"): the game's sound banks and engine recordings decoded as
//! SPEED2.EXE does, the car's, the world's and the front end's voices, the music and the speech, the mix map and
//! the software mixer. On ob-core, ob-formats, ob-map, ob-settings, ob-assets and ob-sim; the library (`nfsu2`)
//! re-exports the module at its old path.

/// This crate's build id (build_support/build_id.rs): the caches its code makes are named and checked by it.
pub const BUILD_ID: ob_core::cache::BuildId = ob_core::cache::BuildId::from_hex(env!("OB_BUILD_ID"));

#[cfg(test)]
mod testkit {
    ob_testkit::bind!();
}

pub mod audio;
