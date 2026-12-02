use crate::channel::Channel;
use crate::shared_params::{Params, PointWriter};

fn to_audio_f32(sample: f64) -> f32 {
    // sample as f32
    sample.clamp(-1.0, 1.0) as f32
}

pub struct Synth {
    channel: Channel,
}

impl Synth {
    pub fn new(sample_rate: f64) -> Self {
        Synth {
            channel: Channel::new(sample_rate)
        }
    }

    pub fn apply_params(&mut self, params: &Params) {
        if let Some(dt) = params.get("dt") {
            self.channel.set_dt(dt);
        }
        if let Some(delay_ms) = params.get("delay_ms") {
            self.channel.set_delay_ms(delay_ms);
        }
        if let Some(comb_feedback) = params.get("comb_feedback") {
            self.channel.set_comb_feedback(comb_feedback);
        }
        if let Some(allpass_coef) = params.get("allpass_coef") {
            self.channel.set_allpass_coef(allpass_coef);
        }
        if let Some(direct_gain) = params.get("direct_gain") {
            self.channel.set_direct_gain(direct_gain);
        }
        if let Some(comb_delay_samps) = params.get("comb_delay_samps") {
            self.channel.set_comb_delay_samps(comb_delay_samps);
        }
        if let Some(allpass_delay_samps) = params.get("allpass_delay_samps") {
            self.channel.set_allpass_delay_samps(allpass_delay_samps);
        }
    }

    pub fn process(&mut self, writer: &mut PointWriter) -> f32 {
        to_audio_f32(self.channel.process())
    }
}
