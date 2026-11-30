//! The one-shot sound player behind the Browser's Play button.

/// Plays one decoded sample (floats at 16-bit scale) on the default audio output. The output opens on the
/// first [`Player::play`]: nothing is opened, and nothing is heard, until the player asks for a sound.
#[derive(Default)]
pub struct Player {
    mixer: Option<ob_audio::audio::mixer::Mixer>,
    tried: bool,
}

impl Player {
    pub fn new() -> Player {
        Player::default()
    }

    /// A player with no output device (tests): its sounds are only queued.
    #[cfg(feature = "dev-harness")]
    pub fn silent(rate: u32) -> Player {
        Player { mixer: Some(ob_audio::audio::mixer::Mixer::offline(rate)), tried: true }
    }

    /// Start `samples` at `rate`. Err: why there is no sound (no output device).
    pub fn play(&mut self, rate: u32, samples: Vec<f32>) -> Result<(), String> {
        if self.mixer.is_none() && !self.tried {
            self.tried = true;
            self.mixer = ob_audio::audio::mixer::Mixer::new();
        }
        let Some(m) = &self.mixer else { return Err("no audio output to play on".into()) };
        m.play(&std::sync::Arc::new((rate, samples)), 0x7F);
        Ok(())
    }

    /// How many sounds are queued or playing.
    pub fn voices(&self) -> usize {
        self.mixer.as_ref().map_or(0, |m| m.voices())
    }
}

#[cfg(all(test, feature = "dev-harness"))]
mod tests {
    use super::Player;

    #[test]
    fn the_browsers_player_opens_nothing_until_it_is_asked_for_a_sound() {
        // No device is touched by making one, and a silent one (no device at all) only queues what it is given.
        assert_eq!(Player::new().voices(), 0);
        let mut p = Player::silent(22050);
        assert_eq!(p.voices(), 0);
        p.play(22050, vec![0.0; 100]).unwrap();
        assert_eq!(p.voices(), 1);
    }
}
