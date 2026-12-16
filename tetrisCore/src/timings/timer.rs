use std::time::{Duration, Instant};

pub struct Timer
{
    duration: Duration,
    start: Instant
}