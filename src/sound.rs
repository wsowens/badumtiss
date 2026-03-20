#[allow(non_upper_case_globals, dead_code)]
pub const C4:f32 = 261.63;
pub const D4:f32 = 293.66;
pub const Ds4:f32 = 311.13;
pub const E4:f32 = 329.63;
pub const F4:f32 = 349.23;
pub const G4:f32 = 392.;
pub const A4:f32 = 440.;
pub const B4:f32 = 493.88;

/// A Note is the platonic ideal of a Sound, 
/// it contains all the relevant information to construct a simple Sound, minus a start time.
pub struct Note {
    pub pitch: f32, // pitch in Hz
    pub sustain_period: f32, // duration of sustain period in s
    pub osc: Oscillator,
    pub env: Envelope
}

impl Note {
    /// Calculate the amplitude a particular timepoint (in secs)
    // For all instances, t is RELATIVE, so t=0 is the note's beginning!
    pub fn waveform(&self, t: f32) -> f32 {
        self.osc.amp(
            t * self.pitch
        ) * 
        self.env(t) 
    }

    pub fn duration(&self) -> f32 {
        self.env.release + self.sustain_period
    }
 
    // calculate the amplitude modifier
    // 1. is assumed to be the maximum amplitude
    /* A few gotchas
    -  If a note is not held long enough to reach its sustain, it must release from the Amplitude its currently at
     */
    pub fn env(&self, t: f32) -> f32 {
        if t > self.sustain_period {
            // calculate amplitude at the end of the sustain
            let end_amp = self.env(self.sustain_period);
            (end_amp / self.env.release * (t - self.sustain_period - self.env.release)).max(0.)
        } else if t < self.env.attack {
            (t / self.env.attack).max(0.)
        } else if t < self.env.attack + self.env.decay {
            self.env.sustain + (1. - self.env.sustain) / self.env.decay * (t - self.env.attack - self.env.decay)     
        } else {
            self.env.sustain
        }
    }
}

pub enum Oscillator {
    Sine,
    Triangle,
    Sawtooth,
    Square
}

use std::f32::consts::PI;
impl Oscillator {
    /// This code assumes phase is provided as time (in secs) / period (in secs) 
    pub fn amp(&self, phase: f32) -> f32 {
        match self {
            Oscillator::Sine => { (phase * PI * 2.).sin() },
            Oscillator::Triangle => { (phase * PI * 2.).sin().asin() },
            Oscillator::Square => { (phase * PI * 2.).sin().signum() },
            Oscillator::Sawtooth => { phase - (phase+0.5).floor() },
        }
    }
}

pub struct Envelope {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32
} 

/// A Sound is a "realized" note. It's the same in every respect, except it includes a start time.
struct Sound {
    // TODO: turn this into a u64
    start: f32,
    note: Note
}