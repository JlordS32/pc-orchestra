use crate::band::Band;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig, I24};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

pub type SharedBand = Arc<Mutex<Band>>;

pub struct Speaker {
    lost: Arc<AtomicBool>,
    _stream: Stream,
}

impl Speaker {
    pub fn open(band: SharedBand) -> Result<Speaker, cpal::Error> {
        let device = cpal::default_host().default_output_device().ok_or(ErrorKind::DeviceNotAvailable)?;
        let config = device.default_output_config()?;
        let lost = Arc::new(AtomicBool::new(false));
        let start = match config.sample_format() {
            SampleFormat::I8 => start::<i8>,
            SampleFormat::I16 => start::<i16>,
            SampleFormat::I24 => start::<I24>,
            SampleFormat::I32 => start::<i32>,
            SampleFormat::U8 => start::<u8>,
            SampleFormat::F32 => start::<f32>,
            SampleFormat::F64 => start::<f64>,
            _ => return Err(ErrorKind::UnsupportedConfig.into()),
        };
        let stream = start(&device, config.into(), band, lost.clone())?;
        stream.play()?;
        Ok(Speaker { lost, _stream: stream })
    }

    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }
}

fn start<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    band: SharedBand,
    lost: Arc<AtomicBool>,
) -> Result<Stream, cpal::Error> {
    let channels = config.channels as usize;
    band.lock().unwrap_or_else(PoisonError::into_inner).change_rate(config.sample_rate as f32);
    device.build_output_stream(
        config,
        move |output: &mut [T], _| {
            let mut band = band.lock().unwrap_or_else(PoisonError::into_inner);
            for frame in output.chunks_mut(channels) {
                let (left, right) = band.next_sample();
                match frame {
                    [only] => *only = T::from_sample((left + right) * 0.5),
                    [first, second, others @ ..] => {
                        *first = T::from_sample(left);
                        *second = T::from_sample(right);
                        others.fill(T::from_sample(0.0));
                    }
                    [] => {}
                }
            }
        },
        move |error: cpal::Error| {
            let harmless =
                matches!(error.kind(), ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged);
            if !harmless {
                lost.store(true, Ordering::Relaxed);
            }
        },
        None,
    )
}
