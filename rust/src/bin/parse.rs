use std::path::PathBuf;
use std::str::FromStr;

use cpal::ErrorKind;
use cpal::traits::StreamTrait;
use cpal::traits::{DeviceTrait, HostTrait};

use rubato::{Fft, FixedSync, Resampler};
use rubato::audioadapter_buffers::direct::InterleavedSlice;
use symphonia::core::audio::sample::Sample;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::FormatOptions;
use symphonia::core::formats::TrackType;
use symphonia::core::formats::probe::Hint;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

fn main() {
    let path = std::env::args().nth(1).expect("uso: parse <archivo.osu>");
    let map = rosu_map::from_path::<rosu_map::Beatmap>(&path).expect("no se pudo parsear: ");
    let song_path = std::path::PathBuf::from(&path)
        .parent()
        .expect("no se pudo obtener el path")
        .join(&map.audio_file);

    
    let host = cpal::default_host();
    let wanted = std::env::args().nth(2);
    let (device, supported_config) = open_device(&host, wanted.as_deref());
    let config = supported_config.config();
    let device_channels = config.channels as usize;
    

    let (samples, song_rate, song_channels) = decode(song_path);
    let samples = resample(samples, song_channels, song_rate, config.sample_rate);

    if song_rate != config.sample_rate {
        println!("dispositivo: {}, Hz, {device_channels} canales", config.sample_rate);
        println!("canción: {}, Hz, {song_channels} canales", song_rate);
    }

    let duration_secs = samples.len() as f64 / song_channels as f64 / config.sample_rate as f64;
    let mut frame = 0usize;

    let stream = device.build_output_stream(
        config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            for out_frame in data.chunks_mut(device_channels) {
                for (c, out) in out_frame.iter_mut().enumerate() {

                    let src_c = c.min(song_channels - 1);
                    *out = samples
                        .get(frame * song_channels + src_c)
                        .copied()
                        .unwrap_or(0.0);
                }
                frame += 1;
            }
        },
        |err| eprintln!("Error en el stream: {:?}", err),
        None
    ).expect("Error getting the stream");

    println!("Reproduciendo {} segundos de audio...", duration_secs);
    stream.play().expect("Error playing the stream");

    std::thread::sleep(std::time::Duration::from_secs_f64(duration_secs));
}

fn open_device(host: &cpal::Host, wanted: Option<&str>) -> (cpal::Device, cpal::SupportedStreamConfig) {
    if let Some(id_str) = wanted {

        let id = cpal::DeviceId::from_str(id_str).expect("ID mal formado");

        match host.device_by_id(&id) {
            Some(device) => match device.default_output_config() {
                Ok(config) => return (device, config),
                Err(e) if e.kind() == ErrorKind::DeviceBusy => {
                    eprintln!("{id_str} esta ocupado por otra aplicacion; uso el dispositivo del sistema");
                }
                Err(e) => eprintln!("{id_str} error al obtener la configuracion: {e}"),
            },
            None => eprintln!("{id_str} no encontrado; uso el dispositivo del sistema"),
        }
    }

    let device = host.default_output_device().expect("no hay dispositivo de salida");
    let config = device.default_output_config().expect("sin config por defecto");
    (device, config)
}

fn decode(song_path: PathBuf) -> (Vec<f32>, u32, usize) {

    let src = std::fs::File::open(song_path).expect("failed to open file");
    let mss = MediaSourceStream::new(Box::new(src), Default::default());
    let meta_opts: MetadataOptions = Default::default();
    let fmt_opts: FormatOptions = Default::default();
    let hint = Hint::new();
    let dec_opts: AudioDecoderOptions = Default::default();

    let mut format = symphonia::default::get_probe()
        .probe(&hint, mss, fmt_opts, meta_opts)
        .expect("unsupported formnat");

    let track = format.default_track(TrackType::Audio).expect("no audio track");

    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(
            track.codec_params.as_ref().expect("codec parameters missing").audio().unwrap(),
            &dec_opts,
        )
        .expect("unsupported codec");

    let track_id = track.id;

    let mut samples: Vec<f32> = Vec::new();
    let mut rate = 0;
    let mut channels = 0;

    while let Some(packet) = format.next_packet().unwrap() {
        if packet.track_id != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(audio_buf) => {

                rate = audio_buf.spec().rate();
                channels = audio_buf.spec().channels().count();

                let start = samples.len();

                samples.resize(start + audio_buf.samples_interleaved(), f32::MID);
                audio_buf.copy_to_slice_interleaved(&mut samples[start..]);
            }
            Err(Error::DecodeError(_)) => (),
            Err(_) => break,
        }
    }

    (samples, rate, channels)
}

fn resample(samples: Vec<f32>, channels: usize, rate_in: u32, rate_out: u32) -> Vec<f32> {
    if rate_in == rate_out {
        return samples;
    }

    let frames = samples.len() / channels;
    let input = InterleavedSlice::new(&samples, channels, frames)
        .expect("tamaño de buffer incorrecto");

    let mut resampler = Fft::<f32>::new(
        rate_in as usize,
        rate_out as usize,
        1024,
        channels,
        FixedSync::Both,
    ).expect("no se pudo crear el resampler");

    let output = resampler
        .process_all(&input, frames, None)
        .expect("error al remuestrear");

    output.take_data()
}