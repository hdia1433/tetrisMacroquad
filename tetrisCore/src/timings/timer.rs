use std::time::{Duration, Instant};

use crate::{communication::Signal, components::Updatable};

pub struct Timer
{
    duration: Duration,
    start: Instant,
    enabled: bool,
    timeout: Signal
}

impl Timer
{
    pub fn new(duration: Duration) -> Self
    {
        Self
        {
            duration,
            start: Instant::now(),
            enabled: false,
            timeout: Signal::new()
        }
    }

    pub fn newAutoStart(duration: Duration) -> Self
    {
        Self
        {
            duration,
            start: Instant::now(),
            enabled: true,
            timeout: Signal::new()
        }
    }

    pub fn timeout(&mut self) -> &mut Signal
    {
        &mut self.timeout
    }

    pub fn start(&mut self)
    {
        self.start = Instant::now();
        self.enabled = true;
    }
}

impl Updatable for Timer
{
    fn update(&mut self)
    {
        if !self.enabled
        {
            return;
        }

        let duration: Duration = self.start.elapsed();

        if duration >= self.duration
        {
            self.timeout.emit(());
            self.enabled = false;
        }
    }
}