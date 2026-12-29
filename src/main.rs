#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

mod audio;
mod synthesis;

use std::{
    iter::zip,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
};

use cpal::traits::StreamTrait;
use eframe::egui;

use crate::{audio::AudioStream, synthesis::ImpulseTrain};

fn main() -> eframe::Result {
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };

    let audio_stream = AudioStream::default();
    let sample_rate = audio_stream.sample_rate();
    let mut impulse = ImpulseTrain::new(0.5, 80, sample_rate);

    let n = 3;

    let freqs: Vec<_> = (0..n).map(|_| Arc::new(AtomicU32::new(40))).collect();
    let freqs_clone = freqs.clone();
    let mut angles = vec![0f32; n];
    let stream = audio_stream.create_output_stream(move || {
        let sample = angles.iter().map(|angle| f32::sin(*angle)).sum::<f32>();
        let sample = sample + impulse.next_sample();
        let sample = sample.clamp(-1.0, 1.0);

        for (freq, angle) in zip(&freqs_clone, &mut angles) {
            *angle += freq.load(Ordering::Relaxed) as f32 * 2.0 * std::f32::consts::PI
                / sample_rate as f32;
        }

        sample
    });

    stream.play().unwrap();

    eframe::run_ui_native("phonomenal", options, move |ui, _frame| {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("A phonomenal application!");
            for freq in freqs.iter() {
                {
                    freq.update(Ordering::Relaxed, Ordering::Relaxed, |mut freq| {
                        ui.add(egui::Slider::new(&mut freq, 40..=500).text("count"));
                        freq
                    });
                }
            }
        });
    })
}
