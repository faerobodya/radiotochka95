use eframe::egui;
use std::collections::HashMap;
use std::io::Cursor;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GeoGifId {
    OnAir,
    SpinningCd,
    CassetteRec,
    DancingNotes,
    ChristmasTree,
    GarlandLights,
    Badge88x31,
    TvCast,
    VideoRobo,
    VideoSnowman,
    VideoNightRoom,
    VideoRiverBridge,
    VideoNeonRain,
    VideoStreamer,
}

impl GeoGifId {
    pub const VIDEO_SCENES: &'static [GeoGifId] = &[
        GeoGifId::VideoRobo,
        GeoGifId::VideoSnowman,
        GeoGifId::VideoNightRoom,
        GeoGifId::VideoRiverBridge,
        GeoGifId::VideoNeonRain,
        GeoGifId::VideoStreamer,
    ];
}

pub struct AnimatedGif {
    pub frames: Vec<(egui::TextureHandle, Duration)>,
    pub size: [f32; 2],
    pub current: usize,
    pub last_step: Instant,
}

impl AnimatedGif {
    pub fn from_bytes(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<Self> {
        let mut opts = gif::DecodeOptions::new();
        opts.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = opts.read_info(Cursor::new(bytes)).ok()?;

        let width = decoder.width() as usize;
        let height = decoder.height() as usize;
        let mut canvas = vec![0u8; width * height * 4];
        let mut raw_frames: Vec<(Vec<u8>, u64)> = Vec::new();

        while let Some(frame) = decoder.read_next_frame().ok()? {
            let prev = if frame.dispose == gif::DisposalMethod::Previous {
                Some(canvas.clone())
            } else {
                None
            };

            let fw = frame.width as usize;
            let fh = frame.height as usize;
            let fx = frame.left as usize;
            let fy = frame.top as usize;

            for row in 0..fh {
                let dy = fy + row;
                if dy >= height {
                    continue;
                }
                for col in 0..fw {
                    let dx = fx + col;
                    if dx >= width {
                        continue;
                    }
                    let src_i = (row * fw + col) * 4;
                    let dst_i = (dy * width + dx) * 4;
                    let a = frame.buffer[src_i + 3];
                    if a > 0 {
                        canvas[dst_i..dst_i + 4].copy_from_slice(&frame.buffer[src_i..src_i + 4]);
                    }
                }
            }

            // GIF delay is in 1/100ths of a second; minimum 40ms
            let delay_ms = (frame.delay as u64 * 10).max(40);
            raw_frames.push((canvas.clone(), delay_ms));

            match frame.dispose {
                gif::DisposalMethod::Background => {
                    for row in 0..fh {
                        let dy = fy + row;
                        if dy >= height {
                            continue;
                        }
                        for col in 0..fw {
                            let dx = fx + col;
                            if dx >= width {
                                continue;
                            }
                            let dst_i = (dy * width + dx) * 4;
                            canvas[dst_i..dst_i + 4].fill(0);
                        }
                    }
                }
                gif::DisposalMethod::Previous => {
                    if let Some(p) = prev {
                        canvas = p;
                    }
                }
                _ => {}
            }
            // Guard against ultra-long unoptimized 1000-frame GIFs
            if raw_frames.len() >= 180 {
                break;
            }
        }

        if raw_frames.is_empty() {
            return None;
        }

        let max_w = 480usize;
        let (out_w, out_h, need_scale) = if width > max_w {
            let nw = max_w;
            let nh = ((height as f32 * (max_w as f32 / width as f32)).round() as usize).max(16);
            (nw, nh, true)
        } else {
            (width, height, false)
        };

        let stride = (raw_frames.len() + 59) / 60;
        let mut frames = Vec::new();
        for (idx, (rgba, delay_ms)) in raw_frames.into_iter().enumerate() {
            if idx % stride != 0 {
                continue;
            }
            let color_image = if need_scale {
                if let Some(img_buf) =
                    image::RgbaImage::from_raw(width as u32, height as u32, rgba)
                {
                    let resized = image::imageops::resize(
                        &img_buf,
                        out_w as u32,
                        out_h as u32,
                        image::imageops::FilterType::Triangle,
                    );
                    egui::ColorImage::from_rgba_unmultiplied([out_w, out_h], resized.as_raw())
                } else {
                    continue;
                }
            } else {
                egui::ColorImage::from_rgba_unmultiplied([out_w, out_h], &rgba)
            };
            let tex = ctx.load_texture(
                format!("geo_{name}_{idx}"),
                color_image,
                egui::TextureOptions::NEAREST,
            );
            frames.push((tex, Duration::from_millis((delay_ms * stride as u64).max(40))));
        }

        if frames.is_empty() {
            return None;
        }

        Some(Self {
            frames,
            size: [out_w as f32, out_h as f32],
            current: 0,
            last_step: Instant::now(),
        })
    }

    pub fn current_texture(&mut self, animate: bool) -> (egui::TextureId, [f32; 2]) {
        if animate && self.frames.len() > 1 {
            let delay = self.frames[self.current].1;
            if self.last_step.elapsed() >= delay {
                self.current = (self.current + 1) % self.frames.len();
                self.last_step = Instant::now();
            }
        }
        (self.frames[self.current].0.id(), self.size)
    }
}

pub struct GeoCitiesBank {
    gifs: HashMap<GeoGifId, AnimatedGif>,
    pub custom_gifs: Vec<(String, AnimatedGif)>,
}

impl GeoCitiesBank {
    pub fn load(ctx: &egui::Context, custom_dir: Option<&std::path::Path>) -> Self {
        let mut gifs = HashMap::new();

        let bundled: &[(GeoGifId, &str, &[u8])] = &[
            (
                GeoGifId::OnAir,
                "on_air",
                include_bytes!("../assets/geocities/on_air.gif"),
            ),
            (
                GeoGifId::SpinningCd,
                "spinning_cd",
                include_bytes!("../assets/geocities/spinning_cd.gif"),
            ),
            (
                GeoGifId::CassetteRec,
                "cassette_rec",
                include_bytes!("../assets/geocities/cassette_rec.gif"),
            ),
            (
                GeoGifId::DancingNotes,
                "dancing_notes",
                include_bytes!("../assets/geocities/dancing_notes.gif"),
            ),
            (
                GeoGifId::ChristmasTree,
                "christmas_tree",
                include_bytes!("../assets/geocities/christmas_tree.gif"),
            ),
            (
                GeoGifId::GarlandLights,
                "garland_lights",
                include_bytes!("../assets/geocities/garland_lights.gif"),
            ),
            (
                GeoGifId::Badge88x31,
                "geocities_88x31",
                include_bytes!("../assets/geocities/geocities_88x31.gif"),
            ),
            (
                GeoGifId::TvCast,
                "tv_cast",
                include_bytes!("../assets/geocities/tv_cast.gif"),
            ),
            (
                GeoGifId::VideoRobo,
                "video_robo",
                include_bytes!("../assets/video_gifs/relaxing_robo.gif"),
            ),
            (
                GeoGifId::VideoSnowman,
                "video_snowman",
                include_bytes!("../assets/video_gifs/snowman.gif"),
            ),
            (
                GeoGifId::VideoNightRoom,
                "video_nightroom",
                include_bytes!("../assets/video_gifs/midnight_owl.gif"),
            ),
            (
                GeoGifId::VideoRiverBridge,
                "video_bridge",
                include_bytes!("../assets/video_gifs/river_bridge.gif"),
            ),
            (
                GeoGifId::VideoNeonRain,
                "video_neonrain",
                include_bytes!("../assets/video_gifs/bladerunner.gif"),
            ),
            (
                GeoGifId::VideoStreamer,
                "video_streamer",
                include_bytes!("../assets/video_gifs/streamer.gif"),
            ),
        ];

        for (id, name, bytes) in bundled {
            if let Some(anim) = AnimatedGif::from_bytes(ctx, name, bytes) {
                gifs.insert(*id, anim);
            }
        }

        let mut bank = Self {
            gifs,
            custom_gifs: Vec::new(),
        };
        if let Some(dir) = custom_dir {
            bank.reload_custom(ctx, dir);
        }
        bank
    }

    pub fn reload_custom(&mut self, ctx: &egui::Context, dir: &std::path::Path) {
        self.custom_gifs.clear();
        let _ = std::fs::create_dir_all(dir);
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten().take(12) {
                let p = entry.path();
                if p.extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("gif"))
                    .unwrap_or(false)
                {
                    if let Ok(bytes) = std::fs::read(&p) {
                        let label = p
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("custom")
                            .to_string();
                        if let Some(anim) = AnimatedGif::from_bytes(ctx, &label, &bytes) {
                            self.custom_gifs.push((label, anim));
                        }
                    }
                }
            }
        }
    }

    pub fn get_mut(&mut self, id: GeoGifId) -> Option<&mut AnimatedGif> {
        self.gifs.get_mut(&id)
    }

    pub fn show(&mut self, ui: &mut egui::Ui, id: GeoGifId, scale: f32, animate: bool) {
        if let Some(gif) = self.gifs.get_mut(&id) {
            let (tex_id, [w, h]) = gif.current_texture(animate);
            let size = egui::vec2(w * scale, h * scale);
            ui.image(egui::load::SizedTexture::new(tex_id, size));
        }
    }
}
