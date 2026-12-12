#[derive(Default)]
pub struct Playback {
    pub position: f32,
    pub playing: bool,
    pub limit: f32,
}

impl Playback {
    pub fn advance(&mut self, elapsed: f32, speed: f32, limit: f32) {
        self.limit = limit;
        if self.playing {
            self.position += elapsed * speed;
        }
        self.position = self.position.min(limit);
        if self.position >= limit {
            self.playing = false;
        }
    }

    pub fn at_end(&self) -> bool {
        self.position >= self.limit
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
        player.advance(1.0, 10.0, 50.0);
        assert_eq!(player.position, 0.0);
        player.playing = true;
        player.advance(1.0, 10.0, 50.0);
        player.playing = false;
        player.advance(1.0, 20.0, 50.0);
        assert_eq!(player.position, 10.0);
        player.playing = true;
        player.advance(1.0, 20.0, 50.0);
        assert_eq!(player.position, 30.0);
        player.advance(2.0, 20.0, 50.0);
        assert_eq!(player.position, 50.0);
        assert!(!player.playing);
        player.reset();
        assert_eq!(player.position, 0.0);
    }

    #[test]
    fn at_end_tracks_position_against_last_limit() {
        let mut player = Playback::default();
        player.playing = true;
        player.advance(1.0, 10.0, 50.0);
        assert!(!player.at_end());
        player.advance(10.0, 10.0, 50.0);
        assert!(player.at_end());
        player.position = 0.0;
        assert!(!player.at_end());
    }
}
