use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const MAX_LAYERS: i16 = 5;
pub const MAX_GUESSES: u8 = 5;
pub const INITIAL_SCORE: i32 = 1000;
pub const LAYER_COST: i32 = 200;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Song {
    pub id: Uuid,
    pub title: String,
    pub artist: String,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RoundStatus {
    Active,
    Won,
    Lost,
    Skipped,
}

impl RoundStatus {
    pub fn as_db_str(self) -> &'static str {
        match self {
            RoundStatus::Active => "active",
            RoundStatus::Won => "won",
            RoundStatus::Lost => "lost",
            RoundStatus::Skipped => "skipped",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Round {
    pub id: Uuid,
    pub song: Song,
    pub status: RoundStatus,
    pub unlocked_layer: i16,
    pub guesses_left: u8,
    pub score: i32,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

impl Round {
    pub fn new(song: Song) -> Self {
        let now: DateTime<Utc> = Utc::now();
        Self {
            id: Uuid::new_v4(),
            song,
            status: RoundStatus::Active,
            unlocked_layer: 1,
            guesses_left: MAX_GUESSES,
            score: 0,
            created_at: now,
            expires_at: now + Duration::hours(1),
        }
    }

    pub fn is_expired(&self) -> bool {
        Utc::now() >= self.expires_at
    }

    pub fn potential_score(&self) -> i32 {
        let extra_layers: i32 = i32::from(self.unlocked_layer - 1);
        (INITIAL_SCORE - extra_layers * LAYER_COST).max(0)
    }

    pub fn to_response(&self) -> RoundResponse {
        // Never leak the song while the round is still active.
        let answer: Option<Song> = if self.status == RoundStatus::Active {
            None
        } else {
            Some(self.song.clone())
        };

        RoundResponse {
            round_id: self.id,
            status: self.status,
            unlocked_layer: self.unlocked_layer,
            guesses_left: self.guesses_left,
            potential_score: if self.status == RoundStatus::Active {
                self.potential_score()
            } else {
                self.score
            },
            score: self.score,
            answer,
            created_at: self.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct RoundResponse {
    pub round_id: Uuid,
    pub status: RoundStatus,
    pub unlocked_layer: i16,
    pub guesses_left: u8,
    pub potential_score: i32,
    pub score: i32,
    pub answer: Option<Song>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct GuessRequest {
    pub song_id: Option<Uuid>,
    pub text: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GuessResponse {
    pub correct: bool,
    pub round: RoundResponse,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

fn normalize(input: &str) -> String {
    let mut out: String = String::new();
    let mut prev_space: bool = true;

    for ch in input.chars() {
        if matches!(ch, '\'' | '\u{2019}' | '`') {
            continue;
        }
        if ch.is_alphanumeric() {
            for c in ch.to_lowercase() {
                out.push(c);
            }
            prev_space = false;
        } else if !prev_space {
            out.push(' ');
            prev_space = true;
        }
    }

    out.trim().to_string()
}

pub fn matches_song_text(song: &Song, input: &str) -> bool {
    let guess: String = normalize(input);
    let title: String = normalize(&song.title);
    let artist: String = normalize(&song.artist);

    if guess.is_empty() || title.is_empty() {
        return false;
    }

    guess == title
        || guess == format!("{artist} {title}")
        || guess == format!("{title} {artist}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_drops_by_200_per_layer() {
        let song = Song {
            id: Uuid::new_v4(),
            title: "Don't Stop Me Now".to_string(),
            artist: "Queen".to_string(),
        };
        let mut round = Round::new(song);

        assert_eq!(round.potential_score(), 1000);
        round.unlocked_layer = 2;
        assert_eq!(round.potential_score(), 800);
        round.unlocked_layer = 5;
        assert_eq!(round.potential_score(), 200);
    }

    #[test]
    fn text_guess_matching() {
        let song = Song {
            id: Uuid::new_v4(),
            title: "Don't Stop Me Now".to_string(),
            artist: "Queen".to_string(),
        };

        assert!(matches_song_text(&song, "dont stop me now"));
        assert!(matches_song_text(&song, "Queen - Don't Stop Me Now"));
        assert!(matches_song_text(&song, "Don't Stop Me Now - Queen"));
        assert!(!matches_song_text(&song, "Queen"));
    }
}
