//! Scoring and gamification system for Neothesia
//!
//! This module provides real-time scoring, streak tracking, star ratings,
//! and performance evaluation inspired by rhythm games like Guitar Hero.

pub mod live_score;
pub mod run_summary;
pub mod stars;
pub mod streak;
pub mod timing;

pub use live_score::LiveScoreTracker;
pub use stars::StarRating;
pub use streak::{StreakMilestone, StreakTracker};
pub use timing::TimingQuality;
