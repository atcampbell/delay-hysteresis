use crate::comb_filter::CombFilter;
use crate::delay::Delay;
use crate::impulse::Impulse;
use crate::lorenz::Lorenz;

const LORENZ_SCALE: f64 = 1.0 / 25.0;

pub struct Channel {
    delay: Delay,
    lorenz: Lorenz,
    impulse: Impulse,
    comb: CombFilter
}

impl Channel {
    pub fn new(sample_rate: f64) -> Channel {
        Channel {
            delay: Delay::new(sample_rate, 150.0, 0.9),
            lorenz: Lorenz::new(),
            impulse: Impulse::new(sample_rate, 1000.0, 0.9),
            comb: CombFilter::new(sample_rate),
        }
    }

    pub fn process(&mut self) -> f64 {
        self.lorenz.step();
        // self.delay.process(self.lorenz.x() * LORENZ_SCALE)
        // self.delay.process(self.impulse.process())


        // self.comb.process(self.impulse.process())
        self.comb.process(self.lorenz.x() * LORENZ_SCALE)
    }

    pub fn set_dt(&mut self, dt: f64) {
        self.lorenz.set_dt(dt);
    }

    pub fn set_delay_ms(&mut self, ms: f64) {
        self.delay.set_ms(ms);
        self.comb.set_delay_samps(ms);
    }
}