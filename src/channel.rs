use crate::comb_enharmonic::CombEnharmonic;
use crate::comb_filter::CombFilter;
use crate::delay::Delay;
use crate::impulse::Impulse;
use crate::lorenz::Lorenz;

const LORENZ_SCALE: f64 = 1.0 / 25.0;

pub struct Channel {
    delay: Delay,
    lorenz: Lorenz,
    impulse: Impulse,
    comb: CombFilter,
    comber: CombEnharmonic
}

impl Channel {
    pub fn new(sample_rate: f64) -> Channel {
        Channel {
            delay: Delay::new(sample_rate, 150.0, 0.9),
            lorenz: Lorenz::new(),
            impulse: Impulse::new(sample_rate, 1000.0, 0.9),
            comb: CombFilter::new(sample_rate),
            comber: CombEnharmonic::new(sample_rate)
        }
    }

    pub fn process(&mut self) -> f64 {
        self.lorenz.step();
        // self.delay.process(self.lorenz.x() * LORENZ_SCALE)
        // self.delay.process(self.impulse.process())


        // self.comber.process(self.impulse.process())
        self.comber.process(self.lorenz.x() * LORENZ_SCALE)

        
        // self.comb.process(self.impulse.process())
        // self.comb.process(self.lorenz.x() * LORENZ_SCALE)
    }

    pub fn set_dt(&mut self, dt: f64) {
        self.lorenz.set_dt(dt);
    }

    pub fn set_delay_ms(&mut self, ms: f64) {
        self.delay.set_ms(ms);
        self.comb.set_delay_samps(ms);
    }

    pub fn set_comb_feedback(&mut self, comb_feedback: f64) {
        self.comber.set_comb_feedback(comb_feedback);
    }

    pub fn set_allpass_coef(&mut self, allpass_coef: f64) {
        self.comber.set_allpass_coef(allpass_coef);
    }

    pub fn set_direct_gain(&mut self, direct_gain: f64) {
        self.comber.set_direct_gain(direct_gain);
    }

    pub fn set_comb_delay_samps(&mut self, comb_delay_samps: f64) {
        self.comber.set_comb_delay_samps(comb_delay_samps);
    }

    pub fn set_allpass_delay_samps(&mut self, allpass_delay_samps: f64) {
        self.comber.set_allpass_delay_samps(allpass_delay_samps);
    }
}