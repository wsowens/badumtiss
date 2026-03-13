use cpal::{FromSample, Sample, Stream, StreamConfig};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use std::sync::mpsc::{self, Sender};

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


    play_song(&config, device, songs::third_kind());
}

// pitch in Hz
// duration in mills
#[derive(Debug, Default)]
struct Note {
    pitch: f32,
    duration: f32,
}

impl Note {
    fn duration(&self) -> f32 {
        self.duration
    }
}


/* 
// Attack, Decay, Sustain, Release in ms
struct Envelope {
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32
}
 */

pub fn beep(config: &StreamConfig, device: cpal::Device) {
    play_song(config, device, vec![Note{pitch:A4, duration: 1000.}])
}

fn play_song(config: &StreamConfig, device: cpal::Device, notes: Vec<Note>) {
    let total_duration: f32 = 
        notes.iter().fold( 100.0, |acc, note: &Note| {note.duration() + acc });
    let (_stream, tx) = run(config, device).unwrap();

    for note in notes {
        tx.send(note).unwrap();
    }
    
    sleep(total_duration as u64)
}


fn run(config: &StreamConfig, device: cpal::Device) -> Result<(Stream, Sender<Note>), String> {
    let sample_rate = config.sample_rate as f32;
    let channels = config.channels as usize;

    let mut sample_clock =  0.0f32;
    let mut current_note: Option<Note> = None;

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

                let calc = (sample_clock * 3.14 * 2. * note.pitch / sample_rate ).sin() * envelope;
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

    pub fn third_kind() -> Vec<Note> {
        vec![
            Note{ pitch: G4, duration: 500.},
            Note{ pitch: A4, duration: 500.},
            Note{ pitch: F4, duration: 500.},
            Note{ pitch: F4/2.0, duration: 500.},
            Note{ pitch: C4, duration: 1000.}
        ]
    }

    pub fn hot_cross_buns() -> Vec<Note> {
        vec![
            Note{pitch: B4, duration: 500.},
            Note{pitch: A4, duration: 500.},
            Note{pitch: G4, duration: 1000.},
            Note{pitch: B4, duration: 500.},
            Note{pitch: A4, duration: 500.},
            Note{pitch: G4, duration: 1000.},
            Note{pitch: G4, duration: 500.},
            Note{pitch: G4, duration: 500.},
            Note{pitch: G4, duration: 500.},
            Note{pitch: G4, duration: 500.},
            Note{pitch: A4, duration: 500.},
            Note{pitch: A4, duration: 500.},
            Note{pitch: A4, duration: 500.},
            Note{pitch: A4, duration: 500.},
            Note{pitch: B4, duration: 500.},
            Note{pitch: A4, duration: 500.},
            Note{pitch: G4, duration: 1000.}
        ]
    }

    pub fn runaway() -> Vec<Note> {
        vec![
            Note{ pitch: E4*8.0, duration: 1000.},
            Note{ pitch: 0.0, duration: 1000.},
            Note{ pitch: E4*8.0, duration: 1000.},
            Note{ pitch: 0.0, duration: 1000.},
            Note{ pitch: E4*8.0, duration: 1000.},
            Note{ pitch: 0.0, duration: 1000.},
            Note{ pitch: E4*2., duration: 1000.},
            Note{ pitch: 0.0, duration: 1000.},
            Note{ pitch: Ds4*8., duration: 1000.},
            Note{ pitch: 0.0, duration: 1000.},
            Note{ pitch: Ds4*8., duration: 1000.},
            Note{ pitch: 0.0, duration: 1000.},
            Note{ pitch: Ds4*8., duration: 1000.},
            Note{ pitch: 0.0, duration: 1000.},
            Note{ pitch: Ds4*4., duration: 1000.},
            Note{ pitch: 0.0, duration: 1000.}
        ]
    }
}