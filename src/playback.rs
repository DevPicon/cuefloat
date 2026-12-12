pub const MAX_FRAME_SECONDS: f32 = 0.1;

#[derive(Default)]
pub struct Playback {
    pub position: f32,
    pub playing: bool,
}

impl Playback {
    pub fn advance(&mut self, elapsed: f32, speed: f32, limit: f32) {
        if self.playing {
            self.position += elapsed.min(MAX_FRAME_SECONDS) * speed;
        }
        self.position = self.position.min(limit);
        if self.position >= limit {
            self.playing = false;
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_resume_change_speed_and_finish() {
        let mut player = Playback::default();
        player.advance(0.0625, 16.0, 5.0);
        assert_eq!(player.position, 0.0);
        player.playing = true;
        player.advance(0.0625, 16.0, 5.0);
        player.playing = false;
        player.advance(0.0625, 32.0, 5.0);
        assert_eq!(player.position, 1.0);
        player.playing = true;
        player.advance(0.0625, 32.0, 5.0);
        assert_eq!(player.position, 3.0);
        player.advance(0.0625, 32.0, 5.0);
        assert_eq!(player.position, 5.0);
        assert!(!player.playing);
        player.reset();
        assert_eq!(player.position, 0.0);
    }

    #[test]
    fn clamps_stalled_frame_deltas() {
        let mut player = Playback::default();
        player.playing = true;
        player.advance(30.0, 60.0, 10_000.0);
        assert!((player.position - MAX_FRAME_SECONDS * 60.0).abs() < 1e-3);
        assert!(player.playing);
        player.advance(0.05, 60.0, 10_000.0);
        assert!((player.position - (MAX_FRAME_SECONDS * 60.0 + 3.0)).abs() < 1e-3);
    }
}
