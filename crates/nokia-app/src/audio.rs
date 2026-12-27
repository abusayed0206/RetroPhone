use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use nokia_core::EmulatorCore;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

/// Sound buffered ahead, in milliseconds: covers a few slow frames without obvious lag.
const BUFFER_MS: usize = 80;

pub struct Audio {
    pub rate: u32,
    queue: Arc<Mutex<VecDeque<i16>>>,
    _stream: cpal::Stream,
}

impl Audio {
    /// `None` when the machine has no usable sound output; games then run silently.
    pub fn open() -> Option<Self> {
        let device = cpal::default_host().default_output_device()?;
        let config: cpal::StreamConfig = device.default_output_config().ok()?.into();
        let channels = usize::from(config.channels);
        let rate = config.sample_rate;
        let queue = Arc::new(Mutex::new(VecDeque::<i16>::new()));
        let source = queue.clone();
        let stream = device
            .build_output_stream(
                config,
                move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    let mut queue = source.lock().unwrap_or_else(PoisonError::into_inner);
                    for frame in out.chunks_mut(channels) {
                        let left = f32::from(queue.pop_front().unwrap_or(0)) / 32768.0;
                        let right = f32::from(queue.pop_front().unwrap_or(0)) / 32768.0;
                        if let [mono] = frame {
                            *mono = f32::midpoint(left, right);
                        } else {
                            frame.fill(0.0);
                            frame[0] = left;
                            frame[1] = right;
                        }
                    }
                },
                |_| {},
                None,
            )
            .ok()?;
        stream.play().ok()?;
        Some(Self {
            rate,
            queue,
            _stream: stream,
        })
    }

    /// Tops the buffer up from the running game.
    pub fn fill(&self, core: &mut impl EmulatorCore) {
        let target = self.rate as usize * BUFFER_MS / 1000 * 2;
        let missing = target.saturating_sub(self.lock().len());
        let mut samples = vec![0; missing];
        core.pull_audio(&mut samples);
        self.lock().extend(samples);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, VecDeque<i16>> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
