use crate::metadata::MetadataService;
use crate::recorder::Recorder;
use crate::stations::Station;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rustfft::{num_complex::Complex, FftPlanner};
use std::collections::VecDeque;
use std::io::{self, Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::{MediaSource, MediaSourceStream};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaybackStatus {
    Stopped,
    Connecting,
    Playing,
    Error(String),
}

pub struct AudioVisualState {
    pub spectrum: [f32; 20],
    pub peaks: [f32; 20],
    pub waveform: [f32; 96],
    pub vu_left: f32,
    pub vu_right: f32,
    pub bitrate_kbps: u32,
}

impl Default for AudioVisualState {
    fn default() -> Self {
        Self {
            spectrum: [0.0; 20],
            peaks: [0.0; 20],
            waveform: [0.0; 96],
            vu_left: 0.0,
            vu_right: 0.0,
            bitrate_kbps: 192,
        }
    }
}

pub const EQ_BAND_FREQS: [f32; 5] = [60.0, 230.0, 910.0, 3600.0, 12000.0];

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct EqParams {
    pub enabled: bool,
    pub bands: [f32; 5],
    pub preamp_db: f32,
    pub stereo_width: f32,
    pub balance: f32,
    pub bass_boost: bool,
    pub soft_limiter: bool,
}

impl Default for EqParams {
    fn default() -> Self {
        Self {
            enabled: false,
            bands: [0.0; 5],
            preamp_db: 0.0,
            stereo_width: 1.0,
            balance: 0.0,
            bass_boost: false,
            soft_limiter: true,
        }
    }
}

#[derive(Clone, Copy)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Biquad {
    fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    fn set_peaking(&mut self, freq: f32, sample_rate: f32, q: f32, gain_db: f32) {
        if gain_db.abs() < 0.05 || sample_rate <= 0.0 {
            self.b0 = 1.0;
            self.b1 = 0.0;
            self.b2 = 0.0;
            self.a1 = 0.0;
            self.a2 = 0.0;
            return;
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let omega = 2.0 * std::f32::consts::PI * (freq / sample_rate).clamp(0.001, 0.45);
        let sn = omega.sin();
        let cs = omega.cos();
        let alpha = sn / (2.0 * q.max(0.2));

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cs;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cs;
        let a2 = 1.0 - alpha / a;

        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = if y.is_finite() { y } else { 0.0 };
        self.y1
    }
}

struct BytePipe {
    buf: Mutex<(VecDeque<u8>, bool)>,
    cv: Condvar,
}

impl BytePipe {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            buf: Mutex::new((VecDeque::with_capacity(128 * 1024), false)),
            cv: Condvar::new(),
        })
    }

    fn push(&self, data: &[u8]) {
        let mut g = self.buf.lock().unwrap();
        if g.1 {
            return;
        }
        // Keep max ~512KB buffered to avoid unbounded growth
        if g.0.len() > 512 * 1024 {
            let drop_n = g.0.len() - 256 * 1024;
            g.0.drain(..drop_n);
        }
        g.0.extend(data);
        self.cv.notify_all();
    }

    fn close(&self) {
        let mut g = self.buf.lock().unwrap();
        g.1 = true;
        self.cv.notify_all();
    }
}

struct PipeReader {
    pipe: Arc<BytePipe>,
}

impl Read for PipeReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let mut g = self.pipe.buf.lock().unwrap();
        while g.0.is_empty() && !g.1 {
            g = self.pipe.cv.wait(g).unwrap();
        }
        if g.0.is_empty() && g.1 {
            return Ok(0);
        }
        let n = out.len().min(g.0.len());
        for dst in out.iter_mut().take(n) {
            *dst = g.0.pop_front().unwrap();
        }
        Ok(n)
    }
}

impl Seek for PipeReader {
    fn seek(&mut self, _pos: SeekFrom) -> io::Result<u64> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "live stream"))
    }
}

impl MediaSource for PipeReader {
    fn is_seekable(&self) -> bool {
        false
    }
    fn byte_len(&self) -> Option<u64> {
        None
    }
}

struct PcmRing {
    samples: VecDeque<f32>,
    source_rate: u32,
}

pub struct RadioEngine {
    pub status: Arc<Mutex<PlaybackStatus>>,
    pub visuals: Arc<Mutex<AudioVisualState>>,
    pub volume: Arc<AtomicU32>, // f32 bits 0.0..1.0
    pub muted: Arc<AtomicBool>,
    pub radio_tochka_dsp: Arc<AtomicBool>,
    pub eq_params: Arc<Mutex<EqParams>>,
    eq_gen: Arc<AtomicU64>,
    generation: Arc<AtomicU64>,
    active_pipe: Arc<Mutex<Option<Arc<BytePipe>>>>,
    pcm_ring: Arc<Mutex<PcmRing>>,
    fft_samples: Arc<Mutex<VecDeque<f32>>>,
    output_rate: u32,
    _cpal_stream: Option<cpal::Stream>,
}

impl RadioEngine {
    pub fn new() -> Self {
        let pcm_ring = Arc::new(Mutex::new(PcmRing {
            samples: VecDeque::with_capacity(44100 * 4),
            source_rate: 44100,
        }));
        let fft_samples = Arc::new(Mutex::new(VecDeque::with_capacity(2048)));
        let visuals = Arc::new(Mutex::new(AudioVisualState::default()));
        let volume = Arc::new(AtomicU32::new(0.8f32.to_bits()));
        let muted = Arc::new(AtomicBool::new(false));
        let radio_tochka_dsp = Arc::new(AtomicBool::new(false));
        let eq_params = Arc::new(Mutex::new(EqParams::default()));
        let eq_gen = Arc::new(AtomicU64::new(1));

        let (stream, output_rate) = Self::init_cpal(
            Arc::clone(&pcm_ring),
            Arc::clone(&fft_samples),
            Arc::clone(&visuals),
            Arc::clone(&volume),
            Arc::clone(&muted),
            Arc::clone(&radio_tochka_dsp),
            Arc::clone(&eq_params),
            Arc::clone(&eq_gen),
        );

        // Background FFT analyzer thread (~30 FPS)
        {
            let fft_buf = Arc::clone(&fft_samples);
            let vis = Arc::clone(&visuals);
            thread::spawn(move || {
                let mut planner = FftPlanner::<f32>::new();
                let fft = planner.plan_fft_forward(1024);
                let mut scratch = vec![Complex { re: 0.0, im: 0.0 }; 1024];
                loop {
                    thread::sleep(Duration::from_millis(33));
                    let snapshot: Vec<f32> = {
                        let q = fft_buf.lock().unwrap();
                        if q.len() < 1024 {
                            Vec::new()
                        } else {
                            q.iter().skip(q.len() - 1024).copied().collect()
                        }
                    };
                    if snapshot.len() == 1024 {
                        for (i, s) in snapshot.iter().enumerate() {
                            // Hann window
                            let w = 0.5
                                * (1.0
                                    - (2.0 * std::f32::consts::PI * i as f32 / 1023.0).cos());
                            scratch[i] = Complex {
                                re: s * w,
                                im: 0.0,
                            };
                        }
                        fft.process(&mut scratch);

                        let mut bands = [0.0f32; 20];
                        // Logarithmic frequency bins from bin 2..420
                        for (b, band) in bands.iter_mut().enumerate() {
                            let f0 = 2.0 * (210.0f32).powf(b as f32 / 20.0);
                            let f1 = 2.0 * (210.0f32).powf((b + 1) as f32 / 20.0);
                            let i0 = (f0 as usize).clamp(1, 510);
                            let i1 = (f1 as usize).clamp(i0 + 1, 511);
                            let mut sum = 0.0f32;
                            for c in &scratch[i0..i1] {
                                sum += c.norm();
                            }
                            let avg = sum / (i1 - i0) as f32;
                            let db = (avg / 28.0).clamp(0.0, 1.5).sqrt().clamp(0.0, 1.0);
                            *band = db;
                        }

                        let mut v = vis.lock().unwrap();
                        for i in 0..20 {
                            v.spectrum[i] = v.spectrum[i] * 0.55 + bands[i] * 0.45;
                            if v.spectrum[i] > v.peaks[i] {
                                v.peaks[i] = v.spectrum[i];
                            } else {
                                v.peaks[i] = (v.peaks[i] - 0.015).max(0.0);
                            }
                        }
                        for (wi, slot) in v.waveform.iter_mut().enumerate() {
                            let idx = (512 + wi * 5).min(1023);
                            *slot = snapshot[idx].clamp(-1.0, 1.0);
                        }
                    } else {
                        let mut v = vis.lock().unwrap();
                        for i in 0..20 {
                            v.spectrum[i] *= 0.8;
                            v.peaks[i] = (v.peaks[i] - 0.015).max(0.0);
                        }
                        for slot in v.waveform.iter_mut() {
                            *slot *= 0.8;
                        }
                        v.vu_left *= 0.8;
                        v.vu_right *= 0.8;
                    }
                }
            });
        }

        Self {
            status: Arc::new(Mutex::new(PlaybackStatus::Stopped)),
            visuals,
            volume,
            muted,
            radio_tochka_dsp,
            eq_params,
            eq_gen,
            generation: Arc::new(AtomicU64::new(0)),
            active_pipe: Arc::new(Mutex::new(None)),
            pcm_ring,
            fft_samples,
            output_rate,
            _cpal_stream: stream,
        }
    }

    pub fn set_eq_params(&self, p: EqParams) {
        *self.eq_params.lock().unwrap() = p;
        self.eq_gen.fetch_add(1, Ordering::Relaxed);
    }

    fn init_cpal(
        pcm_ring: Arc<Mutex<PcmRing>>,
        fft_samples: Arc<Mutex<VecDeque<f32>>>,
        visuals: Arc<Mutex<AudioVisualState>>,
        volume: Arc<AtomicU32>,
        muted: Arc<AtomicBool>,
        radio_tochka_dsp: Arc<AtomicBool>,
        eq_params: Arc<Mutex<EqParams>>,
        eq_gen: Arc<AtomicU64>,
    ) -> (Option<cpal::Stream>, u32) {
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else {
            return (None, 44100);
        };
        let Ok(def_cfg) = device.default_output_config() else {
            return (None, 44100);
        };
        let sample_rate = def_cfg.sample_rate().0;
        let channels = def_cfg.channels() as usize;

        let config = cpal::StreamConfig {
            channels: def_cfg.channels(),
            sample_rate: def_cfg.sample_rate(),
            buffer_size: cpal::BufferSize::Default,
        };

        // Simple 1-pole filter states for "Радіо-точка" wired speaker simulation
        let mut hpf_prev_in = [0.0f32; 2];
        let mut hpf_prev_out = [0.0f32; 2];
        let mut lpf_prev = [0.0f32; 2];
        let mut eq_l = [Biquad::identity(); 5];
        let mut eq_r = [Biquad::identity(); 5];
        let mut local_eq = EqParams::default();
        let mut last_eq_gen = 0u64;
        let mut phase = 0.0f64;
        let mut cur_l = 0.0f32;
        let mut cur_r = 0.0f32;
        let mut next_l = 0.0f32;
        let mut next_r = 0.0f32;
        let mut seeded = false;
        let mut empty_callbacks = 0u32;
        let mut mono_batch: Vec<f32> = Vec::with_capacity(4096);

        let stream = device.build_output_stream(
            &config,
            move |output: &mut [f32], _| {
                let vol = if muted.load(Ordering::Relaxed) {
                    0.0
                } else {
                    f32::from_bits(volume.load(Ordering::Relaxed))
                };
                let dsp = radio_tochka_dsp.load(Ordering::Relaxed);
                let g_now = eq_gen.load(Ordering::Relaxed);
                if g_now != last_eq_gen {
                    if let Ok(p) = eq_params.try_lock() {
                        local_eq = p.clone();
                        last_eq_gen = g_now;
                        for b in 0..5 {
                            let boost = if b == 0 && local_eq.bass_boost { 4.0 } else { 0.0 };
                            let db = if local_eq.enabled {
                                (local_eq.bands[b] + boost).clamp(-15.0, 15.0)
                            } else if local_eq.bass_boost && b == 0 {
                                4.0
                            } else {
                                0.0
                            };
                            eq_l[b].set_peaking(EQ_BAND_FREQS[b], sample_rate as f32, 1.1, db);
                            eq_r[b].set_peaking(EQ_BAND_FREQS[b], sample_rate as f32, 1.1, db);
                        }
                    }
                }
                let preamp = if local_eq.enabled {
                    10.0_f32.powf(local_eq.preamp_db / 20.0)
                } else {
                    1.0
                };
                let width = local_eq.stereo_width.clamp(0.0, 1.8);
                let bal = local_eq.balance.clamp(-1.0, 1.0);
                let bal_l = (1.0 - bal.max(0.0)).clamp(0.0, 1.0);
                let bal_r = (1.0 + bal.min(0.0)).clamp(0.0, 1.0);
                let eq_active = local_eq.enabled || local_eq.bass_boost;

                let mut peak_l = 0.0f32;
                let mut peak_r = 0.0f32;
                mono_batch.clear();

                // Single non-blocking try_lock on the real-time audio thread!
                let Ok(mut ring) = pcm_ring.try_lock() else {
                    // Micro-fade last sample instead of blocking WASAPI or hard-clicking
                    for frame in output.chunks_mut(channels) {
                        cur_l *= 0.995;
                        cur_r *= 0.995;
                        if channels >= 2 {
                            let l0 = cur_l * vol * bal_l;
                            let r0 = cur_r * vol * bal_r;
                            let m0 = 0.5 * (l0 + r0);
                            frame[0] = l0;
                            frame[1] = r0;
                            for extra in &mut frame[2..] {
                                *extra = m0;
                            }
                        } else if channels == 1 {
                            frame[0] = 0.5 * (cur_l + cur_r) * vol;
                        }
                    }
                    return;
                };

                let src_rate = ring.source_rate.max(8000);
                if !seeded {
                    // Wait for ~180ms jitter buffer before initial start to prevent startup stutter
                    if ring.samples.len() >= 16384 {
                        cur_l = ring.samples.pop_front().unwrap_or(0.0);
                        cur_r = ring.samples.pop_front().unwrap_or(0.0);
                        next_l = ring.samples.pop_front().unwrap_or(cur_l);
                        next_r = ring.samples.pop_front().unwrap_or(cur_r);
                        seeded = true;
                        empty_callbacks = 0;
                    } else {
                        output.fill(0.0);
                        return;
                    }
                }

                if ring.samples.len() < 2 {
                    empty_callbacks += 1;
                    if empty_callbacks > 12 {
                        seeded = false;
                    }
                    for frame in output.chunks_mut(channels) {
                        cur_l *= 0.99;
                        cur_r *= 0.99;
                        if channels >= 2 {
                            frame[0] = cur_l * vol * bal_l;
                            frame[1] = cur_r * vol * bal_r;
                        } else if channels == 1 {
                            frame[0] = 0.5 * (cur_l + cur_r) * vol;
                        }
                    }
                    return;
                }
                empty_callbacks = 0;

                let step = src_rate as f64 / sample_rate as f64;
                {
                    for frame in output.chunks_mut(channels) {
                        while phase >= 1.0 {
                            phase -= 1.0;
                            cur_l = next_l;
                            cur_r = next_r;
                            if ring.samples.len() >= 2 {
                                next_l = ring.samples.pop_front().unwrap_or(0.0);
                                next_r = ring.samples.pop_front().unwrap_or(0.0);
                            } else {
                                next_l = cur_l * 0.98;
                                next_r = cur_r * 0.98;
                            }
                        }
                        let t = phase as f32;
                        let mut l = cur_l + (next_l - cur_l) * t;
                        let mut r = cur_r + (next_r - cur_r) * t;
                        phase += step;

                        if eq_active {
                            l *= preamp;
                            r *= preamp;
                            for b in 0..5 {
                                l = eq_l[b].process(l);
                                r = eq_r[b].process(r);
                            }
                        }

                        if (width - 1.0).abs() > 0.01 {
                            let mid = 0.5 * (l + r);
                            let side = 0.5 * (l - r) * width;
                            l = mid + side;
                            r = mid - side;
                        }

                        if dsp {
                            // Authentic wired "Радіо-точка" bandpass + warm transformer saturation
                            let mono = 0.5 * (l + r);
                            let alpha_hp = 0.965; // ~250 Hz HPF
                            let alpha_lp = 0.36; // ~3.8 kHz LPF
                            for ch in 0..2 {
                                let x = mono;
                                let hp = alpha_hp * (hpf_prev_out[ch] + x - hpf_prev_in[ch]);
                                hpf_prev_in[ch] = x;
                                hpf_prev_out[ch] = hp;
                                let lp = lpf_prev[ch] + alpha_lp * (hp - lpf_prev[ch]);
                                lpf_prev[ch] = lp;
                                let warm = (lp * 1.45).tanh() * 0.85;
                                if ch == 0 {
                                    l = warm;
                                } else {
                                    r = warm;
                                }
                            }
                        } else if local_eq.soft_limiter {
                            l = (l * 0.98).tanh();
                            r = (r * 0.98).tanh();
                        }

                        l *= vol * bal_l;
                        r *= vol * bal_r;

                        peak_l = peak_l.max(l.abs());
                        peak_r = peak_r.max(r.abs());
                        mono_batch.push(0.5 * (l + r));

                        if channels >= 2 {
                            frame[0] = l;
                            frame[1] = r;
                            for extra in &mut frame[2..] {
                                *extra = 0.5 * (l + r);
                            }
                        } else if channels == 1 {
                            frame[0] = 0.5 * (l + r);
                        }
                    }
                }
                drop(ring);

                if let Ok(mut q) = fft_samples.try_lock() {
                    for &s in &mono_batch {
                        if q.len() >= 2048 {
                            q.pop_front();
                        }
                        q.push_back(s);
                    }
                }
                if let Ok(mut v) = visuals.try_lock() {
                    v.vu_left = (v.vu_left * 0.65 + peak_l.min(1.0) * 0.35).min(1.0);
                    v.vu_right = (v.vu_right * 0.65 + peak_r.min(1.0) * 0.35).min(1.0);
                }
            },
            |_| {},
            None,
        );

        if let Ok(st) = stream {
            let _ = st.play();
            (Some(st), sample_rate)
        } else {
            (None, 44100)
        }
    }

    pub fn set_volume(&self, v: f32) {
        self.volume.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn get_volume(&self) -> f32 {
        f32::from_bits(self.volume.load(Ordering::Relaxed))
    }

    pub fn play_station(
        &self,
        station: &'static Station,
        metadata: Arc<MetadataService>,
        recorder: Arc<Mutex<Recorder>>,
        on_track_change: Arc<Mutex<Option<Box<dyn Fn(&str) + Send + Sync>>>>,
    ) {
        let my_gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        if let Some(old_pipe) = self.active_pipe.lock().unwrap().take() {
            old_pipe.close();
        }
        {
            let mut ring = self.pcm_ring.lock().unwrap();
            ring.samples.clear();
        }
        *self.status.lock().unwrap() = PlaybackStatus::Connecting;

        metadata.set_station(
            station.id,
            station.metadata_source,
            station.full_name,
            station.short_name,
            station.fallback_cover_url,
            Some(Arc::clone(&recorder)),
        );

        let status = Arc::clone(&self.status);
        let visuals = Arc::clone(&self.visuals);
        let generation = Arc::clone(&self.generation);
        let active_pipe = Arc::clone(&self.active_pipe);
        let pcm_ring = Arc::clone(&self.pcm_ring);
        let _out_rate = self.output_rate;

        thread::spawn(move || {
            let client = reqwest::blocking::Client::builder()
                .timeout(None)
                .connect_timeout(Duration::from_secs(8))
                .build()
                .unwrap_or_else(|_| reqwest::blocking::Client::new());

            let mut mirror_idx = 0usize;
            while generation.load(Ordering::SeqCst) == my_gen {
                let url = station.stream_urls[mirror_idx % station.stream_urls.len()];
                mirror_idx += 1;

                let resp = client
                    .get(url)
                    .header("Icy-MetaData", "1")
                    .header("User-Agent", "WinampMPEG/5.0 (Radiotochka95)")
                    .send();

                let mut resp = match resp {
                    Ok(r) if r.status().is_success() => r,
                    Ok(r) => {
                        *status.lock().unwrap() =
                            PlaybackStatus::Error(format!("HTTP {}", r.status()));
                        thread::sleep(Duration::from_secs(2));
                        continue;
                    }
                    Err(e) => {
                        *status.lock().unwrap() = PlaybackStatus::Error(format!("Помилка мережі: {e}"));
                        thread::sleep(Duration::from_secs(2));
                        continue;
                    }
                };

                let metaint: usize = resp
                    .headers()
                    .get("icy-metaint")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);

                let br: u32 = resp
                    .headers()
                    .get("icy-br")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(192);
                visuals.lock().unwrap().bitrate_kbps = br;

                let pipe = BytePipe::new();
                *active_pipe.lock().unwrap() = Some(Arc::clone(&pipe));

                // Spawn Symphonia MP3 decoder thread for this connection
                let dec_pipe = Arc::clone(&pipe);
                let dec_ring = Arc::clone(&pcm_ring);
                let dec_status = Arc::clone(&status);
                let dec_gen = Arc::clone(&generation);
                thread::spawn(move || {
                    decode_stream_loop(dec_pipe, dec_ring, dec_status, dec_gen, my_gen);
                });

                // Read HTTP body & strip ICY metadata cleanly
                let mut audio_left = metaint;
                let mut buf = [0u8; 8192];
                let mut last_schedule_poll = Instant::now();

                loop {
                    if generation.load(Ordering::SeqCst) != my_gen {
                        pipe.close();
                        return;
                    }

                    let poll_interval = match station.metadata_source {
                        crate::stations::MetadataSource::Tavr(_) => Duration::from_secs(12),
                        _ => Duration::from_secs(60),
                    };
                    if last_schedule_poll.elapsed() > poll_interval {
                        last_schedule_poll = Instant::now();
                        metadata.refresh_station_metadata(
                            station.id.to_string(),
                            station.metadata_source,
                            station.full_name.to_string(),
                            station.short_name.to_string(),
                            station.fallback_cover_url.to_string(),
                            Some(Arc::clone(&recorder)),
                        );
                    }

                    if metaint == 0 {
                        match resp.read(&mut buf) {
                            Ok(0) => break,
                            Ok(n) => {
                                recorder.lock().unwrap().write_audio_chunk(&buf[..n]);
                                pipe.push(&buf[..n]);
                            }
                            Err(_) => break,
                        }
                    } else {
                        if audio_left > 0 {
                            let want = audio_left.min(buf.len());
                            match resp.read(&mut buf[..want]) {
                                Ok(0) => break,
                                Ok(n) => {
                                    audio_left -= n;
                                    recorder.lock().unwrap().write_audio_chunk(&buf[..n]);
                                    pipe.push(&buf[..n]);
                                }
                                Err(_) => break,
                            }
                        } else {
                            // Read 1 metadata length byte
                            let mut len_b = [0u8; 1];
                            if resp.read_exact(&mut len_b).is_err() {
                                break;
                            }
                            let meta_len = (len_b[0] as usize) * 16;
                            if meta_len > 0 {
                                let mut meta_buf = vec![0u8; meta_len];
                                if resp.read_exact(&mut meta_buf).is_err() {
                                    break;
                                }
                                if let Some(title) = parse_icy_stream_title(&meta_buf) {
                                    metadata.on_icy_title(
                                        station.id,
                                        station.full_name,
                                        &title,
                                        station.fallback_cover_url,
                                    );
                                    recorder
                                        .lock()
                                        .unwrap()
                                        .on_track_changed(station.short_name, &title);
                                    if let Some(cb) = &*on_track_change.lock().unwrap() {
                                        cb(&title);
                                    }
                                }
                            }
                            audio_left = metaint;
                        }
                    }
                }

                pipe.close();
                if generation.load(Ordering::SeqCst) != my_gen {
                    return;
                }
                *status.lock().unwrap() = PlaybackStatus::Connecting;
                thread::sleep(Duration::from_secs(1));
            }
        });
    }

    pub fn stop(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        if let Some(pipe) = self.active_pipe.lock().unwrap().take() {
            pipe.close();
        }
        self.pcm_ring.lock().unwrap().samples.clear();
        *self.status.lock().unwrap() = PlaybackStatus::Stopped;
    }
}

fn decode_stream_loop(
    pipe: Arc<BytePipe>,
    pcm_ring: Arc<Mutex<PcmRing>>,
    status: Arc<Mutex<PlaybackStatus>>,
    generation: Arc<AtomicU64>,
    my_gen: u64,
) {
    let reader = PipeReader { pipe };
    let mss = MediaSourceStream::new(Box::new(reader), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp3");

    let probed = match symphonia::default::get_probe().format(
        &hint,
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    ) {
        Ok(p) => p,
        Err(e) => {
            if generation.load(Ordering::SeqCst) == my_gen {
                *status.lock().unwrap() = PlaybackStatus::Error(format!("Декодер: {e}"));
            }
            return;
        }
    };

    let mut format = probed.format;
    let Some(track) = format.default_track() else {
        return;
    };
    let track_id = track.id;
    let codec_params = track.codec_params.clone();

    let mut decoder =
        match symphonia::default::get_codecs().make(&codec_params, &DecoderOptions::default()) {
            Ok(d) => d,
            Err(_) => return,
        };

    let mut sample_buf: Option<SampleBuffer<f32>> = None;
    let mut marked_playing = false;

    while generation.load(Ordering::SeqCst) == my_gen {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(_) => break,
        };
        if packet.track_id() != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(decoded) => {
                let spec = *decoded.spec();
                let frames = decoded.frames();
                if frames == 0 {
                    continue;
                }
                if sample_buf.is_none() {
                    sample_buf = Some(SampleBuffer::<f32>::new(decoded.capacity() as u64, spec));
                }
                let sbuf = sample_buf.as_mut().unwrap();
                sbuf.copy_interleaved_ref(decoded);
                let data = sbuf.samples();
                let ch = spec.channels.count().max(1);

                loop {
                    if generation.load(Ordering::SeqCst) != my_gen {
                        return;
                    }
                    let ring_len = pcm_ring.lock().unwrap().samples.len();
                    if ring_len < 44100 * 3 {
                        break;
                    }
                    thread::sleep(Duration::from_millis(15));
                }

                {
                    let mut ring = pcm_ring.lock().unwrap();
                    ring.source_rate = spec.rate;
                    if ch >= 2 {
                        for frame in data.chunks_exact(ch) {
                            ring.samples.push_back(frame[0]);
                            ring.samples.push_back(frame[1]);
                        }
                    } else {
                        for &s in data {
                            ring.samples.push_back(s);
                            ring.samples.push_back(s);
                        }
                    }
                }

                if !marked_playing && generation.load(Ordering::SeqCst) == my_gen {
                    *status.lock().unwrap() = PlaybackStatus::Playing;
                    marked_playing = true;
                }
            }
            Err(symphonia::core::errors::Error::DecodeError(_)) => continue,
            Err(_) => break,
        }
    }
}

fn parse_icy_stream_title(raw: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(raw);
    let marker = "StreamTitle='";
    let start = text.find(marker)? + marker.len();
    let rest = &text[start..];
    let end = rest.find("';").or_else(|| rest.find('\''))?;
    let title = rest[..end].trim();
    if title.is_empty() {
        None
    } else {
        Some(title.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_icy_metadata_ukrainian() {
        let raw = "StreamTitle='М'ЯТА - Зима (На вокзалі жінки тримають дітей)';StreamUrl='';\0\0".as_bytes();
        assert_eq!(
            parse_icy_stream_title(raw).as_deref(),
            Some("М'ЯТА - Зима (На вокзалі жінки тримають дітей)")
        );
        assert_eq!(parse_icy_stream_title(b"StreamTitle='';"), None);
    }

    #[test]
    fn eq_peaking_biquad_boosts_target_band() {
        let mut f = Biquad::identity();
        f.set_peaking(1000.0, 44100.0, 1.1, 6.0);
        let mut energy = 0.0f32;
        for n in 0..256 {
            let s = (2.0 * std::f32::consts::PI * 1000.0 * n as f32 / 44100.0).sin();
            let y = f.process(s);
            assert!(y.is_finite());
            if n >= 64 {
                energy += y * y;
            }
        }
        assert!(energy > 120.0);
    }
}
