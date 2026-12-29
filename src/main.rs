#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

mod audio;
mod synthesis;

use std::{
    collections::VecDeque,
    iter::zip,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
};

use cpal::traits::StreamTrait;
use eframe::egui::{self, Sense, Stroke, Vec2};
use ringbuf::{
    HeapRb,
    traits::{Consumer, Producer, Split},
};

use crate::{
    audio::AudioStream,
    synthesis::{AntiResonator, ImpulseTrain, Resonator},
};

fn main() -> eframe::Result {
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1920.0, 1080.0]),
        ..Default::default()
    };

    let audio_stream = AudioStream::default();
    let sample_rate = audio_stream.sample_rate();

    log::info!("starting with sample rate: {sample_rate} Hz");

    let mut impulse = ImpulseTrain::new(1.0, 100, sample_rate);
    let mut resonator = Resonator::new(800.0, 100.0, sample_rate);
    let mut anti_resonator = AntiResonator::new(1500.0, 6000.0, sample_rate);

    let n = 2;

    let rb = HeapRb::<f32>::new(10000000);
    let (mut prod, mut cons) = rb.split();
    let mut samples = VecDeque::<f32>::new();

    let freqs: Vec<_> = (0..n).map(|_| Arc::new(AtomicU32::new(40))).collect();
    let freqs_clone = freqs.clone();
    let mut angles = vec![0f32; n];
    let stream = audio_stream.create_output_stream(move || {
        let sample = anti_resonator.apply(resonator.apply(impulse.next_sample()));
        // let sample = angles.iter().map(|angle| f32::sin(*angle)).sum::<f32>() / n as f32;
        // let sample = sample + impulse.next_sample();
        let sample = sample.clamp(-1.0, 1.0);

        for (freq, angle) in zip(&freqs_clone, &mut angles) {
            *angle += freq.load(Ordering::Relaxed) as f32 * 2.0 * std::f32::consts::PI
                / sample_rate as f32;
        }

        if let Err(_) = prod.try_push(sample) {
            log::warn!("could not push sample into ringbuf");
        }

        sample
    });

    let mut playing = true;

    stream.play().unwrap();

    eframe::run_ui_native("phonomenal", options, move |ui, _frame| {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("A phonomenal application!");
            if ui.button("Play/Pause").clicked() {
                playing = !playing;
                if playing {
                    stream.play().unwrap();
                } else {
                    stream.pause().unwrap();
                }
            }
            for freq in freqs.iter() {
                {
                    freq.update(Ordering::Relaxed, Ordering::Relaxed, |mut freq| {
                        ui.add(egui::Slider::new(&mut freq, 40..=500).text("count"));
                        freq
                    });
                }
            }

            let dt = ui.input(|i| i.stable_dt);

            let woah = (sample_rate as f32 * dt * 2.0) as usize;

            // log::debug!("{} {woah} {}", cons.vacant_len(), 1.0 / dt);
            for sample in cons.pop_iter().take(woah) {
                if samples.len() >= 10000 {
                    samples.pop_front();
                }
                samples.push_back(sample);
            }

            let width = ui.available_width();
            let height = ui.available_height();

            let (response, painter) =
                ui.allocate_painter(egui::Vec2::new(width, height), Sense::hover());
            let rect = response.rect;
            // painter.rect_filled(rect, 0.0, Color32::WHITE);
            painter.line(
                samples
                    .iter()
                    .enumerate()
                    .map(|(index, sample)| {
                        rect.left_center() + Vec2::new(index as f32 / 5.0, -sample * height / 3.0)
                    })
                    .collect(),
                Stroke::new(2.0, egui::Color32::WHITE),
            );

            ui.request_repaint();
        });
    })
}
