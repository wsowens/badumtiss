use cpal::{FromSample, Sample, Stream, StreamConfig};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use rand::prelude::*;
use std::cmp::{self, Reverse};
use std::fmt::Binary;
use std::sync::mpsc::{self, Sender};
use std::collections::BinaryHeap;

#[allow(non_upper_case_globals, dead_code)]
mod pitch {
    pub const C4:f32 = 261.63;
    pub const D4:f32 = 293.66;
    pub const Ds4:f32 = 311.13;
    pub const E4:f32 = 329.63;
    pub const F4:f32 = 349.23;
    pub const G4:f32 = 392.;
    pub const A4:f32 = 440.;
    pub const B4:f32 = 493.88;
}
use pitch::*;


fn main() {
    let host = cpal::default_host();
    let device = host.default_output_device().expect("Could not get an output device!");
    let mut supported_configs_range = device.supported_output_configs()
        .expect("error while querying configs");
    let supported_config = supported_configs_range.next()
        .expect("no supported config?!")
        .with_max_sample_rate();
    eprintln!("{:#?}", supported_config);
    let config: StreamConfig = supported_config.into();


    //play_simple_song(&config, device, songs::third_kind());
    beep(&config, device);
}

// pitch in Hz
// duration in mills
#[derive(Debug, Default, Clone)]
struct SimpleNote {
    pitch: f32,
    duration: f32,
}

impl SimpleNote {
    fn duration(&self) -> f32 {
        self.duration
    }

    // t: ms since start
    fn calc(&self, t: f32) -> f32 {
        self.envelope(t) * sawtooth(self.pitch * t /1000.)
    }

    // t: ms since start
    // simple envelope to prevent weirdnes
    fn envelope(&self, t: f32) -> f32 {
        if t < 10. {
            (t / 10.).max(0.)
        } else if t < self.duration - 10. {
            1. 
        } else {
            ((self.duration - t) / 10.).max(0.)
        }
    }
}

#[derive(Debug)]
struct Sound {
    start: f32, // clock time
    note: SimpleNote,
}

impl Sound {
    // t = time in ms
    // returns amplitude of this note
    fn calc(&self, t: f32) -> f32 {
        self.note.calc(t-self.start)
    }

    fn done(&self, t: f32) -> bool {
        t > (self.start + self.note.duration())
    }
}


// Comparisons of Sound are implemented solely based on their start value
// This is so we can use a heap
// TODO: we should just throw away values NA 
impl PartialEq for Sound {
    fn eq(&self, other: &Self) -> bool {
        self.start == other.start 
    }
}

impl PartialOrd for Sound {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        self.start.partial_cmp(&other.start) 
    }
}

impl Eq for Sound {}
impl Ord for Sound {
    // for our implementation purposes, we want a minheap
    // NAs should therefore seem like the lowest possible values (so we can see them)
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        match self.partial_cmp(other) {
            Some(ord) => ord,
            None =>  {
                if self.start.is_nan() {
                    cmp::Ordering::Less
                } else {
                    cmp::Ordering::Greater
                }
            }
        }
    }
}

/*
    let note = SimpleNote{ pitch: A4, duration: 250. };
    let mut notes: Vec<Sound> = vec![];

    let mut rng = rand::rng();

    for _ in 0..10 {
        notes.push(Sound{ start: rng.random(), note: note.clone()});
    }

    println!("Before sorting\n: {notes:#?}");
    let mut min_heap = BinaryHeap::new(); 
    for n in notes.into_iter() {
        min_heap.push(Reverse(n));
    }
    println!("After sorting");
    while let Some(Reverse(n)) = min_heap.pop() {
        println!("{n:?}")
    } 

 */

/*
struct ComplexNote {
    // Pitch in Hz
    pitch: f32,
    osc: Oscillator,
    env: Envelope,
}

impl ComplexNote {
}

enum Oscillator {
    Sin,
}

// Attack, Decay, Sustain, Release in ms
struct Envelope {
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32
}
*/

pub fn beep(config: &StreamConfig, device: cpal::Device) {
    play_simple_song(config, device, vec![SimpleNote{pitch:A4, duration: 1000.}])
}

fn play_simple_song(config: &StreamConfig, device: cpal::Device, notes: Vec<SimpleNote>) {
    let (_stream, tx) = run_complex(config, device).unwrap();

    let mut total_duration: f32 = 0.;
    for note in notes {
        let sound =  Sound{start: total_duration, note: note};
        total_duration += sound.note.duration();
        eprintln!("Sending {sound:?}");
        tx.send(sound).unwrap();
    }
    total_duration += 200.;
    
    eprintln!("Sleeping for: {total_duration}");
    sleep(total_duration as u64);
    eprintln!("Main thread woke up");
}

fn run_complex(config: &StreamConfig, device: cpal::Device) -> Result<(Stream, Sender<Sound>), String> {
    let sample_rate = config.sample_rate as f32;
    let channels = config.channels as usize;

    let mut sample_clock =  0.0f32;
    let mut playing_sounds: Vec<Sound> = vec![];
    let (tx, rec) = mpsc::channel::<Sound>();

    let mut play_notes  = move || {
        // tick the sample_clock
        sample_clock += 1.;
        // time in ms
        let time = sample_clock / sample_rate * 1000.;

        if (sample_clock % 50_000.0) == 1. {
            eprintln!("{sample_clock}\t{time}\t{playing_sounds:?}")
        }

        // check the queue for any notes to be added to the heap
        loop {
            match rec.try_recv() {
                Ok(sound) => {
                    eprintln!("Log [{time}]: {sound:?}");
                    if sound.start < time {
                        eprintln!("Warning [{time}]: {sound:?} is starting late ");
                    } 
                    playing_sounds.push(sound); 
                }
                err => {
                    // Handle this error later
                    // Queue is either empty, or hung up
                    // eprintln!("Error: {err:?} ");
                    break;
                }
            }
        }

        // replace this with a circular buffer, possibly one shared between threads
        // currently, we're doing a lot of computations that amount to 0 basically
        let mut calc = 0.;
        // for sound in playing_sounds.iter() {
        //    calc += sound.calc(time); 
        // }
        if playing_sounds.len() > 0 {
            calc += playing_sounds[0].calc(time);
        }
        if calc != 0. {
            // eprintln!("Log [{time}]\tCalc: {calc}")
        }

        // drop any sounds that are done
        let len = playing_sounds.len();
        playing_sounds.retain(|s| !s.done(time));
        let diff = len - playing_sounds.len();
        if diff > 0 {
            eprintln!("Log [{time}]\tDropped {diff} sounds")
        }
        calc
    };

    let stream = device.build_output_stream(
        &config,
        move |data, _: &cpal::OutputCallbackInfo| { 
            write_data::<f32>(data, channels,  &mut play_notes);
        },
        |err| eprintln!("an error occurred on stream: {err}"),
        None
    ).unwrap();
    stream.play().unwrap();

    eprintln!("Stream launched successfully");
    Ok((stream, tx))
}

fn run(config: &StreamConfig, device: cpal::Device) -> Result<(Stream, Sender<SimpleNote>), String> {
    let sample_rate = config.sample_rate as f32;
    let channels = config.channels as usize;

    let mut sample_clock =  0.0f32;
    let mut current_note: Option<SimpleNote> = None;

    let (tx, rec) = mpsc::channel();
    let mut generate_sine  = move || {
        if (sample_clock % 10000.0) == 1. {
            eprintln!("{sample_clock}\t{current_note:?}")
        }
        match &current_note {
            Some(note) => {
                sample_clock += 1.0;
                // envelope: very simple 100ms attack and release to prevent 'clipping' sound
                let ramp_samples = 960.;
                let envelope = 
                    if sample_clock < ramp_samples {
                        sample_clock / ramp_samples
                    } else if (note.duration/1000.*sample_rate - sample_clock) < ramp_samples {
                        (note.duration/1000.*sample_rate - sample_clock) / ramp_samples
                    } else {
                        1.
                    };

                let calc = triangle(sample_clock * 3.14 * 2. * note.pitch / sample_rate ) * envelope;
                if sample_clock > sample_rate * (note.duration / 1000.) {
                    sample_clock = 0.0;
                    current_note = None;    
                }
                calc
            }
            None => {
            match rec.try_recv() {
                Ok(new_note) => {
                    eprintln!("New note");
                    current_note = Some(new_note);
                    0.0
                }
                _ =>  { /* no note, do nothing */ 0.0 }
            }
                
            }
        }
    };

    let stream = device.build_output_stream(
        &config,
        move |data, _: &cpal::OutputCallbackInfo| { 
            write_data::<f32>(data, channels,  &mut generate_sine);
        },
        |err| eprintln!("an error occurred on stream: {err}"),
        None
    ).unwrap();
    stream.play().unwrap();

    eprintln!("Stream launched successfully");
    Ok((stream, tx))
}

#[inline(always)]
fn sine(x: f32) -> f32 {
    (x * 3.14 * 2.).sin()
}
#[inline(always)]
fn square(x: f32) -> f32 {
    (x*3.14 * 2.).sin().signum()
}
#[inline(always)]
fn triangle(x: f32) -> f32 {
    (x *3.14 * 2.).sin().asin()
}
#[inline(always)]
fn sawtooth(t: f32) -> f32 {
    t - (t+0.5).floor()
}

fn write_data<T>(output: &mut [T], channels: usize, next_sample: &mut dyn FnMut() -> f32)
where
    T: Sample + FromSample<f32>,
{
    for frame in output.chunks_mut(channels) {
        let value: T = T::from_sample(next_sample());
        for sample in frame.iter_mut() {
            *sample = value;
        }
    }
}
fn sleep(millis: u64) {
    std::thread::sleep(std::time::Duration::from_millis(millis));
}

#[allow(dead_code)]
mod songs {
    use super::*;

    pub fn third_kind() -> Vec<SimpleNote> {
        vec![
            SimpleNote{ pitch: G4, duration: 500.},
            SimpleNote{ pitch: A4, duration: 500.},
            SimpleNote{ pitch: F4, duration: 500.},
            SimpleNote{ pitch: F4/2.0, duration: 500.},
            SimpleNote{ pitch: C4, duration: 1000.}
        ]
    }

    pub fn hot_cross_buns() -> Vec<SimpleNote> {
        vec![
            SimpleNote{pitch: B4, duration: 500.},
            SimpleNote{pitch: A4, duration: 500.},
            SimpleNote{pitch: G4, duration: 1000.},
            SimpleNote{pitch: B4, duration: 500.},
            SimpleNote{pitch: A4, duration: 500.},
            SimpleNote{pitch: G4, duration: 1000.},
            SimpleNote{pitch: G4, duration: 500.},
            SimpleNote{pitch: G4, duration: 500.},
            SimpleNote{pitch: G4, duration: 500.},
            SimpleNote{pitch: G4, duration: 500.},
            SimpleNote{pitch: A4, duration: 500.},
            SimpleNote{pitch: A4, duration: 500.},
            SimpleNote{pitch: A4, duration: 500.},
            SimpleNote{pitch: A4, duration: 500.},
            SimpleNote{pitch: B4, duration: 500.},
            SimpleNote{pitch: A4, duration: 500.},
            SimpleNote{pitch: G4, duration: 1000.}
        ]
    }

    pub fn runaway() -> Vec<SimpleNote> {
        vec![
            SimpleNote{ pitch: E4*8.0, duration: 1000.},
            SimpleNote{ pitch: 0.0, duration: 1000.},
            SimpleNote{ pitch: E4*8.0, duration: 1000.},
            SimpleNote{ pitch: 0.0, duration: 1000.},
            SimpleNote{ pitch: E4*8.0, duration: 1000.},
            SimpleNote{ pitch: 0.0, duration: 1000.},
            SimpleNote{ pitch: E4*2., duration: 1000.},
            SimpleNote{ pitch: 0.0, duration: 1000.},
            SimpleNote{ pitch: Ds4*8., duration: 1000.},
            SimpleNote{ pitch: 0.0, duration: 1000.},
            SimpleNote{ pitch: Ds4*8., duration: 1000.},
            SimpleNote{ pitch: 0.0, duration: 1000.},
            SimpleNote{ pitch: Ds4*8., duration: 1000.},
            SimpleNote{ pitch: 0.0, duration: 1000.},
            SimpleNote{ pitch: Ds4*4., duration: 1000.},
            SimpleNote{ pitch: 0.0, duration: 1000.}
        ]
    }
}