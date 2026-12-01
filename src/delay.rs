use crate::dc_block::DcBlock;

const MAX_DELAY_MS: f64 = 5000.0;

pub struct Delay {
    buffer: Vec<f64>,
    delay_time_samps: f64,
    feedback: f64,
    sample_rate: f64,
    write_pos: usize,
    balance: f64,
    dc_block: DcBlock,
}

fn crossfade(in1: f64, in2: f64, crossfade: f64) -> f64 {
    ((1.0 - crossfade) * in1) + (crossfade * in2)
}

fn ms_to_samps(sample_rate: f64, ms: f64) -> f64 {
    ms / (1000.0 / sample_rate)
}

impl Delay {
    pub fn new(sample_rate: f64, delay_time_ms: f64, balance: f64) -> Delay {
        let buffer_length = ms_to_samps(sample_rate, MAX_DELAY_MS);
        let buffer = vec![0.0; buffer_length as usize];

        let delay_time_samps = ms_to_samps(sample_rate, delay_time_ms) % buffer_length;

        web_sys::console::error_1(&format!("Delay buffer len samps: {}", buffer.len()).into());
        web_sys::console::error_1(&format!("Delay time samps: {}", delay_time_samps).into());

        Delay {
            dc_block: DcBlock::new(sample_rate),
            feedback: 0.8,
            write_pos: 0,
            buffer,
            sample_rate,
            balance,
            delay_time_samps,
        }
    }

    pub fn set_ms(&mut self, ms: f64) {
        self.delay_time_samps = ms_to_samps(self.sample_rate, ms) % self.buffer.len() as f64;
    }

    fn linear_interpolation(&self) -> f64 {
        let n = self.buffer.len();

        // remember delay time is being used to calculate where to read relative to the write position...
        // split the delay into whole samples and a fraction, e.g. 150.37 -> 150 and 0.37
        let whole = self.delay_time_samps.floor();
        let frac = self.delay_time_samps - whole;
        let whole = whole as usize;

        // the two samples either side of the read point, measured back from write_pos:
        // `whole` samples ago and `whole + 1` samples ago, wrapped into the buffer
        let index_a = (self.write_pos + n - whole) % n;
        let index_b = (self.write_pos + n - whole - 1) % n;

        // frac = 0 gives all of a, frac = 1 gives all of b
        let interpolated = (1.0 - frac) * self.buffer[index_a] + frac * self.buffer[index_b];
        interpolated
    }

    fn write(&mut self, input: f64) {
        self.buffer[self.write_pos] = input;
        self.write_pos = (self.write_pos + 1) % self.buffer.len();
    }

    // TODO add other interpolations
    fn read(&self) -> f64 {
        self.linear_interpolation()

        // whole-sample read, kept for comparison
        // let read_index = if self.write_pos >= self.delay_samps { self.write_pos - self.delay_samps } else { self.buffer.len() - ( self.delay_samps - self.write_pos ) };
        // let out = self.buffer[read_index];
        // out
        // let out = self.buffer[self.read_pos];
    }

    pub fn process(&mut self, input: f64) -> f64 {
        let delayed_sig = self.dc_block.process(self.read());
        let mut out = input + (delayed_sig * self.feedback);
        self.write(out);
        out = crossfade(input, out, self.balance);
        out
    }
}
