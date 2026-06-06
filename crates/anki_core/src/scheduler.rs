use chrono::{DateTime, Utc};

use crate::domain::{Card, CardState, DeckOptions, Rating, ReviewLog};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum SchedulerError {
    #[error("invalid rating")]
    InvalidRating,
}

pub struct Scheduler;

impl Scheduler {
    pub fn answer_card(
        card: &mut Card,
        rating: Rating,
        options: &DeckOptions,
        now: DateTime<Utc>,
    ) -> Result<ReviewLog, SchedulerError> {
        let state_before = card.state;
        let ease_before = card.ease_factor;

        match card.state {
            CardState::New => Self::answer_new(card, rating, options, now),
            CardState::Learning => Self::answer_learning(card, rating, options, now),
            CardState::Review => Self::answer_review(card, rating, options, now),
            CardState::Relearning => Self::answer_relearning(card, rating, options, now),
        }

        card.reps += 1;
        card.last_reviewed_at = Some(now);

        Ok(ReviewLog {
            id: Uuid::new_v4(),
            card_id: card.id,
            rating,
            state_before,
            state_after: card.state,
            interval: card.interval,
            ease_factor: ease_before,
            reviewed_at: now,
        })
    }

    fn answer_new(card: &mut Card, rating: Rating, options: &DeckOptions, now: DateTime<Utc>) {
        card.ease_factor = options.starting_ease;
        match rating {
            Rating::Again => {
                card.state = CardState::Learning;
                card.learning_step = 0;
                card.due = now.timestamp() + options.learning_steps[0] as i64;
            }
            Rating::Hard => {
                card.state = CardState::Learning;
                card.learning_step = 0;
                let step = options.learning_steps.first().copied().unwrap_or(60);
                card.due = now.timestamp() + (step as f32 * options.hard_interval_factor) as i64;
            }
            Rating::Good => {
                card.state = CardState::Learning;
                card.learning_step = 0;
                card.due = now.timestamp() + options.learning_steps[0] as i64;
            }
            Rating::Easy => {
                card.state = CardState::Review;
                card.interval = options.easy_interval;
                card.due = Self::day_number(now) + options.easy_interval as i64;
                card.learning_step = 0;
            }
        }
    }

    fn answer_learning(card: &mut Card, rating: Rating, options: &DeckOptions, now: DateTime<Utc>) {
        let steps = &options.learning_steps;
        match rating {
            Rating::Again => {
                card.learning_step = 0;
                card.due = now.timestamp() + steps[0] as i64;
            }
            Rating::Hard => {
                let idx = (card.learning_step as usize).min(steps.len().saturating_sub(1));
                let step = steps[idx];
                card.due = now.timestamp() + (step as f32 * options.hard_interval_factor) as i64;
            }
            Rating::Good => {
                let next = card.learning_step + 1;
                if next as usize >= steps.len() {
                    card.state = CardState::Review;
                    card.interval = options.graduating_interval;
                    card.due = Self::day_number(now) + options.graduating_interval as i64;
                    card.learning_step = 0;
                } else {
                    card.learning_step = next;
                    card.due = now.timestamp() + steps[next as usize] as i64;
                }
            }
            Rating::Easy => {
                card.state = CardState::Review;
                card.interval = options.easy_interval;
                card.due = Self::day_number(now) + options.easy_interval as i64;
                card.learning_step = 0;
            }
        }
    }

    fn answer_review(card: &mut Card, rating: Rating, options: &DeckOptions, now: DateTime<Utc>) {
        match rating {
            Rating::Again => {
                card.lapses += 1;
                card.state = CardState::Relearning;
                card.learning_step = 0;
                card.ease_factor = (card.ease_factor - 0.2).max(1.3);
                let step = options.relearning_steps.first().copied().unwrap_or(600);
                card.due = now.timestamp() + step as i64;
            }
            Rating::Hard => {
                card.ease_factor = (card.ease_factor - 0.15).max(1.3);
                let new_interval =
                    ((card.interval as f32) * options.hard_interval_factor).round() as u32;
                card.interval = new_interval.max(1);
                card.due = Self::day_number(now) + card.interval as i64;
            }
            Rating::Good => {
                let new_interval =
                    ((card.interval as f32) * card.ease_factor).round() as u32;
                card.interval = new_interval.max(1);
                card.due = Self::day_number(now) + card.interval as i64;
            }
            Rating::Easy => {
                card.ease_factor += 0.15;
                let new_interval = ((card.interval as f32) * card.ease_factor * options.easy_bonus)
                    .round() as u32;
                card.interval = new_interval.max(1);
                card.due = Self::day_number(now) + card.interval as i64;
            }
        }
    }

    fn answer_relearning(
        card: &mut Card,
        rating: Rating,
        options: &DeckOptions,
        now: DateTime<Utc>,
    ) {
        let steps = &options.relearning_steps;
        match rating {
            Rating::Again => {
                card.learning_step = 0;
                card.due = now.timestamp() + steps.first().copied().unwrap_or(600) as i64;
            }
            Rating::Hard => {
                let idx = (card.learning_step as usize).min(steps.len().saturating_sub(1));
                let step = steps[idx];
                card.due = now.timestamp() + (step as f32 * options.hard_interval_factor) as i64;
            }
            Rating::Good => {
                let next = card.learning_step + 1;
                if next as usize >= steps.len() {
                    card.state = CardState::Review;
                    let new_interval = (card.interval as f32 * 0.5).round() as u32;
                    card.interval = new_interval.max(1);
                    card.due = Self::day_number(now) + card.interval as i64;
                    card.learning_step = 0;
                } else {
                    card.learning_step = next;
                    card.due = now.timestamp() + steps[next as usize] as i64;
                }
            }
            Rating::Easy => {
                card.state = CardState::Review;
                let new_interval = (card.interval as f32 * options.easy_bonus).round() as u32;
                card.interval = new_interval.max(1);
                card.due = Self::day_number(now) + card.interval as i64;
                card.learning_step = 0;
            }
        }
    }

    /// Days since Unix epoch (Anki-style day number).
    pub fn day_number(now: DateTime<Utc>) -> i64 {
        now.timestamp() / 86_400
    }

    pub fn is_due(card: &Card, now: DateTime<Utc>) -> bool {
        match card.state {
            CardState::New => true,
            CardState::Learning | CardState::Relearning => now.timestamp() >= card.due,
            CardState::Review => Self::day_number(now) >= card.due,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DeckOptions;

    fn opts() -> DeckOptions {
        DeckOptions::default()
    }

    fn now() -> DateTime<Utc> {
        Utc::now()
    }

    #[test]
    fn new_good_enters_learning() {
        let mut card = Card::new(Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let log = Scheduler::answer_card(&mut card, Rating::Good, &opts(), now()).unwrap();
        assert_eq!(log.state_before, CardState::New);
        assert_eq!(card.state, CardState::Learning);
    }

    #[test]
    fn new_easy_graduates() {
        let mut card = Card::new(Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        Scheduler::answer_card(&mut card, Rating::Easy, &opts(), now()).unwrap();
        assert_eq!(card.state, CardState::Review);
        assert_eq!(card.interval, opts().easy_interval);
    }

    #[test]
    fn review_again_enters_relearning() {
        let mut card = Card::new(Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        card.state = CardState::Review;
        card.interval = 10;
        card.due = Scheduler::day_number(now());
        Scheduler::answer_card(&mut card, Rating::Again, &opts(), now()).unwrap();
        assert_eq!(card.state, CardState::Relearning);
        assert_eq!(card.lapses, 1);
    }

    #[test]
    fn learning_good_graduates_after_steps() {
        let mut card = Card::new(Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        card.state = CardState::Learning;
        let steps = opts().learning_steps.len() as u32;
        for _ in 0..steps {
            Scheduler::answer_card(&mut card, Rating::Good, &opts(), now()).unwrap();
        }
        assert_eq!(card.state, CardState::Review);
    }
}
