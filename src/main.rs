use cpal::{Data, FromSample, Sample, SampleFormat, StreamConfig};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use std::sync::mpsc;

const C4:f32 = 261.63;
const D4:f32 = 293.66;
const E4:f32 = 329.63;
const F4:f32 = 349.23;
const G4:f32 = 392.;
const A4:f32 = 440.;
const B4:f32 = 493.88;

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


    run(&config, device).unwrap();
}

fn run(config: &StreamConfig, device: cpal::Device) -> Result<(), String> {
    let sample_rate = config.sample_rate as f32;
    let channels = config.channels as usize;

    let mut pitch: f32 = G4;
    let mut sample_clock =  0.0f32;

    let (tx, rec) = mpsc::channel();
    let mut generate_sine  = move || {
        sample_clock += 1.0;
        
        if let Ok(new_pitch) = rec.try_recv() {
            pitch = new_pitch;
        }
        let calc = (sample_clock * 3.14 * 2. * pitch / sample_rate).sin();
        calc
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

    println!("Playing sound...");
    tx.send(B4).unwrap();
    sleep(500);
    tx.send(A4).unwrap();
    sleep(500);
    tx.send(G4).unwrap();
    sleep(1000);
    tx.send(B4).unwrap();
    sleep(500);
    tx.send(A4).unwrap();
    sleep(500);
    tx.send(G4).unwrap();
    sleep(1000);

    tx.send(G4).unwrap();
    sleep(500);
    tx.send(G4).unwrap();
    sleep(500);
    tx.send(G4).unwrap();
    sleep(500);
    tx.send(G4).unwrap();
    sleep(500);

    tx.send(A4).unwrap();
    sleep(500);
    tx.send(A4).unwrap();
    sleep(500);
    tx.send(A4).unwrap();
    sleep(500);
    tx.send(A4).unwrap();
    sleep(500);

    tx.send(G4).unwrap();
    sleep(500);
    tx.send(G4).unwrap();
    sleep(500);
    tx.send(G4).unwrap();
    sleep(500);
    tx.send(G4).unwrap();
    sleep(500);

    tx.send(B4).unwrap();
    sleep(500);
    tx.send(B4).unwrap();
    sleep(500);
    tx.send(B4).unwrap();
    sleep(500);
    tx.send(B4).unwrap();
    sleep(500);
    tx.send(B4).unwrap();
    sleep(500);
    tx.send(A4).unwrap();
    sleep(500);
    tx.send(G4).unwrap();
    sleep(1000);
    tx.send(B4).unwrap();
    sleep(500);
    tx.send(A4).unwrap();
    sleep(500);
    tx.send(G4).unwrap();
    sleep(1000);

    Ok(())
}

fn sleep(millis: u64) {
    std::thread::sleep(std::time::Duration::from_millis(millis));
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