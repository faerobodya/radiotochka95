use crate::audio::{EqParams, PlaybackStatus, RadioEngine, EQ_BAND_FREQS};
use crate::chromecast::{CastDevice, CastStatus, ChromecastManager};
use crate::geocities::{GeoCitiesBank, GeoGifId};
use crate::i18n::{detect_installer_lang, tr, Lang};
use crate::metadata::MetadataService;
use crate::realtone::{
    copy_to_target_folder, detect_phone_storage_roots, launch_windows_bluetooth_wizard,
    make_mp3_realtone, make_wav_realtone,
};
use crate::recorder::{Recorder, RecordingState};
use crate::stations::{Station, STATIONS};
use crate::theme::{
    apply_win95_style, draw_analog_vu, draw_bevel, draw_neon_garland, draw_new_year_countdown,
    draw_pixel_phone_animation, draw_pixel_snow, draw_rainbow_hr, draw_rotary_knob,
    draw_speaker_grille, draw_vfd_spectrum, get_palette, install_retro_fonts, retro_button,
    Palette, ThemeMode,
};
use crate::updater::{AppUpdater, UpdateStatus};
use chrono::{Local, Timelike};
use directories::ProjectDirs;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum BottomTab {
    CoolPanel,
    FeaturePhone,
    Chromecast,
    Recordings,
    ScheduleAndTimer,
    SettingsAndUpdate,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsSubTab {
    Equalizer,
    Appearance,
    RadioAndFiles,
    Updates,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct AppSettings {
    station_idx: usize,
    theme: ThemeMode,
    lang: Lang,
    garland_enabled: bool,
    snow_enabled: bool,
    new_year_countdown: bool,
    geocities_enabled: bool,
    analog_dsp: bool,
    show_ru_independent: bool,
    volume: f32,
    stop_after_next_song: bool,
    manual_cast_ip: String,
    alarm_enabled: bool,
    alarm_hour: u32,
    alarm_minute: u32,
    update_manifest_url: String,
    visualizer_style: u8,
    video_gif_idx: usize,
    video_gif_overlay: bool,
    eq: EqParams,
}

impl Default for AppSettings {
    fn default() -> Self {
        let detected = detect_installer_lang();
        Self {
            station_idx: 0, // Радіоточка by default!
            theme: ThemeMode::RadioTochka95,
            lang: detected,
            garland_enabled: true,
            snow_enabled: true,
            new_year_countdown: true,
            geocities_enabled: true,
            analog_dsp: false,
            show_ru_independent: detected == Lang::Ru,
            volume: 0.80,
            stop_after_next_song: true,
            manual_cast_ip: String::new(),
            alarm_enabled: false,
            alarm_hour: 7,
            alarm_minute: 0,
            update_manifest_url: "https://radiotochka95.netlify.app/version.json".to_string(),
            visualizer_style: 0,
            video_gif_idx: 0,
            video_gif_overlay: true,
            eq: EqParams::default(),
        }
    }
}

pub struct RadiotochkaApp {
    engine: RadioEngine,
    metadata: Arc<MetadataService>,
    recorder: Arc<Mutex<Recorder>>,
    chromecast: Arc<ChromecastManager>,
    updater: Arc<AppUpdater>,
    gifs: Option<GeoCitiesBank>,
    cover_tex: Option<(String, egui::TextureHandle)>,
    logo_tex: Option<egui::TextureHandle>,

    settings: AppSettings,
    settings_path: PathBuf,
    gifs_dir: PathBuf,
    realtones_dir: PathBuf,
    active_tab: BottomTab,
    settings_tab: SettingsSubTab,
    schedule_only_upcoming: bool,
    compact_mode: bool,
    fullscreen: bool,
    show_history_window: bool,
    last_styled_theme: Option<ThemeMode>,

    selected_rec_idx: usize,
    realtone_start_sec: f32,
    realtone_dur_sec: f32,
    realtone_lofi_boost: bool,
    last_realtone_path: Option<PathBuf>,
    phone_ring_until: Option<Instant>,
    phone_drives: Vec<PathBuf>,

    garland_pattern: usize,
    last_pattern_switch: Instant,
    start_instant: Instant,
    sleep_until: Option<Instant>,
    last_alarm_trigger_minute: Option<u32>,
    status_toast: Option<(String, Instant)>,
    last_cast_title: String,
    track_cb: Arc<Mutex<Option<Box<dyn Fn(&str) + Send + Sync>>>>,

    tray_rx: Option<tray_icon::menu::MenuEventReceiver>,
    _tray: Option<tray_icon::TrayIcon>,
    tray_play_id: Option<tray_icon::menu::MenuId>,
    tray_rec_id: Option<tray_icon::menu::MenuId>,
    tray_show_id: Option<tray_icon::menu::MenuId>,
    tray_quit_id: Option<tray_icon::menu::MenuId>,

    capture_dir: Option<PathBuf>,
    capture_step: usize,
    capture_last_switch: Instant,
    capture_requested: bool,
}

impl RadiotochkaApp {
    pub fn new(cc: &eframe::CreationContext<'_>, capture_dir: Option<PathBuf>) -> Self {
        install_retro_fonts(&cc.egui_ctx);

        let dirs = ProjectDirs::from("ua", "SuspilneRetro", "Radiotochka95");
        let data_dir = dirs
            .as_ref()
            .map(|d| d.data_local_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("data"));
        let _ = std::fs::create_dir_all(&data_dir);

        let rec_dir = directories::UserDirs::new()
            .and_then(|u| u.audio_dir().map(|p| p.join("Radiotochka95")))
            .unwrap_or_else(|| data_dir.join("recordings"));
        let realtones_dir = rec_dir.join("Realtones");
        let gifs_dir = data_dir.join("gifs");

        let settings_path = data_dir.join("settings.json");
        let mut settings: AppSettings = std::fs::read_to_string(&settings_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if settings.update_manifest_url.trim().is_empty() {
            settings.update_manifest_url =
                "https://radiotochka95.netlify.app/version.json".to_string();
        }

        let is_capture = capture_dir.is_some();
        if is_capture {
            settings.volume = 0.0;
            settings.theme = ThemeMode::RadioTochka95;
            settings.garland_enabled = true;
            settings.snow_enabled = true;
            settings.new_year_countdown = true;
            settings.geocities_enabled = true;
            settings.analog_dsp = true;
            settings.station_idx = 0;
        }

        apply_win95_style(&cc.egui_ctx, settings.theme);

        let logo_tex = image::load_from_memory(include_bytes!("../assets/logo.png"))
            .ok()
            .map(|im| {
                let rgba = im.to_rgba8();
                let ci = egui::ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    &rgba,
                );
                cc.egui_ctx
                    .load_texture("official_logo_banner", ci, egui::TextureOptions::NEAREST)
            });

        let engine = RadioEngine::new();
        engine.set_volume(settings.volume);
        engine
            .radio_tochka_dsp
            .store(settings.analog_dsp, std::sync::atomic::Ordering::Relaxed);
        engine.set_eq_params(settings.eq.clone());

        let metadata = MetadataService::new(data_dir);
        let recorder = Arc::new(Mutex::new(Recorder::new(rec_dir)));
        let chromecast = ChromecastManager::new();
        let updater = AppUpdater::new();
        let gifs = Some(GeoCitiesBank::load(&cc.egui_ctx, Some(&gifs_dir)));
        let phone_drives = detect_phone_storage_roots();

        let track_cb: Arc<Mutex<Option<Box<dyn Fn(&str) + Send + Sync>>>> =
            Arc::new(Mutex::new(None));

        let (tray, tray_play_id, tray_rec_id, tray_show_id, tray_quit_id) = Self::build_tray();
        let tray_rx = if tray.is_some() {
            Some(tray_icon::menu::MenuEvent::receiver().clone())
        } else {
            None
        };

        let mut app = Self {
            engine,
            metadata,
            recorder,
            chromecast,
            updater,
            gifs,
            cover_tex: None,
            logo_tex,
            settings,
            settings_path,
            gifs_dir,
            realtones_dir,
            active_tab: BottomTab::CoolPanel,
            settings_tab: SettingsSubTab::Equalizer,
            schedule_only_upcoming: true,
            compact_mode: false,
            fullscreen: false,
            show_history_window: false,
            last_styled_theme: None,
            selected_rec_idx: 0,
            realtone_start_sec: 15.0,
            realtone_dur_sec: 25.0,
            realtone_lofi_boost: true,
            last_realtone_path: None,
            phone_ring_until: None,
            phone_drives,
            garland_pattern: 0,
            last_pattern_switch: Instant::now(),
            start_instant: Instant::now(),
            sleep_until: None,
            last_alarm_trigger_minute: None,
            status_toast: None,
            last_cast_title: String::new(),
            track_cb,
            tray_rx,
            _tray: tray,
            tray_play_id,
            tray_rec_id,
            tray_show_id,
            tray_quit_id,
            capture_dir,
            capture_step: 0,
            capture_last_switch: Instant::now(),
            capture_requested: false,
        };

        // Start playing the selected station right away!
        let st_idx = app.settings.station_idx.min(STATIONS.len() - 1);
        app.settings.station_idx = st_idx;
        app.start_station(st_idx);
        app
    }

    fn build_tray() -> (
        Option<tray_icon::TrayIcon>,
        Option<tray_icon::menu::MenuId>,
        Option<tray_icon::menu::MenuId>,
        Option<tray_icon::menu::MenuId>,
        Option<tray_icon::menu::MenuId>,
    ) {
        let icon_bytes = include_bytes!("../assets/radiotochka.ico");
        let Ok(img) = image::load_from_memory(icon_bytes) else {
            return (None, None, None, None, None);
        };
        let rgba = img.resize_exact(32, 32, image::imageops::FilterType::Nearest).to_rgba8();
        let Ok(tray_ico) = tray_icon::Icon::from_rgba(rgba.into_raw(), 32, 32) else {
            return (None, None, None, None, None);
        };

        let menu = tray_icon::menu::Menu::new();
        let show_item = tray_icon::menu::MenuItem::new("Показати вікно", true, None);
        let play_item = tray_icon::menu::MenuItem::new("Грати / Стоп", true, None);
        let rec_item = tray_icon::menu::MenuItem::new("Запис поточної пісні", true, None);
        let quit_item = tray_icon::menu::MenuItem::new("Вихід", true, None);

        let show_id = show_item.id().clone();
        let play_id = play_item.id().clone();
        let rec_id = rec_item.id().clone();
        let quit_id = quit_item.id().clone();

        let _ = menu.append(&show_item);
        let _ = menu.append(&play_item);
        let _ = menu.append(&rec_item);
        let _ = menu.append(&tray_icon::menu::PredefinedMenuItem::separator());
        let _ = menu.append(&quit_item);

        let tray = tray_icon::TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Радіо-Точка 95 • Суспільне Радіо")
            .with_icon(tray_ico)
            .build()
            .ok();

        (tray, Some(play_id), Some(rec_id), Some(show_id), Some(quit_id))
    }

    fn current_station(&self) -> &'static Station {
        &STATIONS[self.settings.station_idx.min(STATIONS.len() - 1)]
    }

    fn save_settings(&self) {
        if self.capture_dir.is_some() {
            return;
        }
        if let Ok(json) = serde_json::to_string_pretty(&self.settings) {
            let _ = std::fs::write(&self.settings_path, json);
        }
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.status_toast = Some((msg.into(), Instant::now()));
    }

    fn start_station(&mut self, idx: usize) {
        self.settings.station_idx = idx.min(STATIONS.len() - 1);
        let station = self.current_station();
        self.engine.play_station(
            station,
            Arc::clone(&self.metadata),
            Arc::clone(&self.recorder),
            Arc::clone(&self.track_cb),
        );

        // If actively casting, switch Chromecast stream too!
        let cast_active = matches!(
            *self.chromecast.status.lock().unwrap(),
            CastStatus::Casting { .. }
        );
        if cast_active {
            self.chromecast.update_now_playing(
                station.stream_urls[0],
                station.full_name,
                station.tagline,
                station.fallback_cover_url,
            );
        }
        self.save_settings();
    }

    fn toggle_play_stop(&mut self) {
        let playing = !matches!(*self.engine.status.lock().unwrap(), PlaybackStatus::Stopped);
        if playing {
            self.engine.stop();
        } else {
            self.start_station(self.settings.station_idx);
        }
    }

    fn toggle_record_now(&mut self) {
        let mut rec = self.recorder.lock().unwrap();
        if rec.is_recording() {
            rec.stop();
            if let Some(m) = rec.last_completed_message.clone() {
                drop(rec);
                self.set_toast(m);
            }
        } else {
            let st_name = self.current_station().short_name;
            let cur = self.metadata.current.lock().unwrap();
            let title = if !cur.stream_title.is_empty() {
                cur.stream_title.clone()
            } else if !cur.program_title.is_empty() {
                cur.program_title.clone()
            } else {
                st_name.to_string()
            };
            drop(cur);
            match rec.start_now(st_name, &title) {
                Ok(_) => {
                    drop(rec);
                    self.set_toast("Запис розпочато!");
                }
                Err(e) => {
                    drop(rec);
                    self.set_toast(e);
                }
            }
        }
    }

    fn toggle_arm_next_song(&mut self) {
        let mut rec = self.recorder.lock().unwrap();
        if rec.is_armed() {
            rec.stop();
            drop(rec);
            self.set_toast("Очікування наступної пісні скасовано");
        } else {
            let cur_title = self.metadata.current.lock().unwrap().stream_title.clone();
            rec.arm_next_song(&cur_title, self.settings.stop_after_next_song);
            drop(rec);
            self.set_toast("Озброєно! Почне запис, щойно почнеться наступна пісня");
        }
    }

    fn tick_timers_and_tray(&mut self, ctx: &egui::Context) {
        // Check sleep timer
        if let Some(until) = self.sleep_until {
            if Instant::now() >= until {
                self.sleep_until = None;
                self.engine.stop();
                self.recorder.lock().unwrap().stop();
                self.set_toast("Таймер сну спрацював — радіо-точку вимкнено");
            }
        }

        // Check wake-up alarm ("Будильник радіо-точки")
        if self.settings.alarm_enabled {
            let now = Local::now();
            let h = now.hour();
            let m = now.minute();
            let key = h * 60 + m;
            if h == self.settings.alarm_hour
                && m == self.settings.alarm_minute
                && self.last_alarm_trigger_minute != Some(key)
            {
                self.last_alarm_trigger_minute = Some(key);
                if matches!(*self.engine.status.lock().unwrap(), PlaybackStatus::Stopped) {
                    self.start_station(self.settings.station_idx);
                    self.set_toast("Доброго ранку! Спрацював будильник Радіо-Точки!");
                }
            }
        }

        // Cycle garland animation pattern every 6 seconds
        if self.last_pattern_switch.elapsed() > Duration::from_secs(6) {
            self.garland_pattern = (self.garland_pattern + 1) % 3;
            self.last_pattern_switch = Instant::now();
        }

        // Update Chromecast metadata when song changes
        {
            let cur = self.metadata.current.lock().unwrap();
            let title_now = cur.stream_title.clone();
            let cover_now = cur.cover_url.clone().unwrap_or_default();
            drop(cur);
            if !title_now.is_empty() && title_now != self.last_cast_title {
                self.last_cast_title = title_now.clone();
                if matches!(
                    *self.chromecast.status.lock().unwrap(),
                    CastStatus::Casting { .. }
                ) {
                    let st = self.current_station();
                    self.chromecast.update_now_playing(
                        st.stream_urls[0],
                        st.full_name,
                        &title_now,
                        &cover_now,
                    );
                }
            }
        }

        // Handle tray icon clicks
        if let Some(rx) = &self.tray_rx {
            let mut actions = Vec::new();
            while let Ok(ev) = rx.try_recv() {
                actions.push(ev.id);
            }
            for id in actions {
                if self.tray_quit_id.as_ref() == Some(&id) {
                    self.engine.stop();
                    self.recorder.lock().unwrap().stop();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else if self.tray_show_id.as_ref() == Some(&id) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                } else if self.tray_play_id.as_ref() == Some(&id) {
                    self.toggle_play_stop();
                } else if self.tray_rec_id.as_ref() == Some(&id) {
                    self.toggle_record_now();
                }
            }
        }
    }

    fn ensure_cover_texture(&mut self, ctx: &egui::Context) -> Option<egui::TextureId> {
        let Ok(cur) = self.metadata.current.try_lock() else {
            return self.cover_tex.as_ref().map(|(_, h)| h.id());
        };
        let url_key = cur.cover_url.clone().unwrap_or_default();
        if let Some((cached_key, handle)) = &self.cover_tex {
            if *cached_key == url_key && cur.cover_rgba.is_some() {
                return Some(handle.id());
            }
        }
        if let Some((w, h, rgba)) = &cur.cover_rgba {
            let img = egui::ColorImage::from_rgba_unmultiplied([*w as usize, *h as usize], rgba);
            let tex = ctx.load_texture("album_cover", img, egui::TextureOptions::LINEAR);
            let id = tex.id();
            self.cover_tex = Some((url_key, tex));
            return Some(id);
        }
        None
    }

    fn draw_cover_jewel_case(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: Palette) {
        let size = Vec2::new(124.0, 124.0);
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        draw_bevel(ui.painter(), rect, pal, true, Some(Color32::from_rgb(20, 20, 24)));

        // Left plastic CD jewel case spine
        let spine = Rect::from_min_max(rect.min + Vec2::splat(2.0), Pos2::new(rect.left() + 12.0, rect.bottom() - 2.0));
        ui.painter().rect_filled(spine, 0.0, Color32::from_rgb(38, 38, 44));
        for y in (0..11).map(|i| spine.top() + 8.0 + i as f32 * 10.0) {
            ui.painter().line_segment(
                [Pos2::new(spine.left() + 2.0, y), Pos2::new(spine.right() - 2.0, y)],
                Stroke::new(1.0, Color32::from_rgb(76, 76, 86)),
            );
        }

        let art_rect = Rect::from_min_max(
            Pos2::new(spine.right() + 1.0, rect.top() + 3.0),
            Pos2::new(rect.right() - 3.0, rect.bottom() - 3.0),
        );

        if let Some(tex_id) = self.ensure_cover_texture(ctx) {
            ui.painter().image(
                tex_id,
                art_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            ui.painter().rect_filled(art_rect, 0.0, Color32::from_rgb(28, 34, 48));
            ui.painter().text(
                art_rect.center(),
                egui::Align2::CENTER_CENTER,
                "СУСПІЛЬНЕ\nРАДІО",
                egui::FontId::monospace(12.0),
                pal.lcd_amber,
            );
        }

        // Authentic 90s plastic jewel-case diagonal glare
        ui.painter().line_segment(
            [art_rect.left_top() + Vec2::new(4.0, 0.0), art_rect.left_top() + Vec2::new(38.0, 34.0)],
            Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 255, 255, 45)),
        );
        ui.painter().rect_stroke(
            art_rect,
            0.0,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 70)),
            egui::StrokeKind::Inside,
        );
    }

    fn draw_compact_mode(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, pal: Palette, time_sec: f64) {
        if self.settings.garland_enabled || self.settings.theme == ThemeMode::NewYear1998 {
            draw_neon_garland(ui, time_sec, self.garland_pattern);
        }
        let st = self.current_station();
        let (cur_stream_title, cur_program_title) = {
            let cur = self.metadata.current.lock().unwrap();
            (cur.stream_title.clone(), cur.program_title.clone())
        };
        let status = self.engine.status.lock().unwrap().clone();
        let vis = self.engine.visuals.lock().unwrap();
        let spec = vis.spectrum;
        let peaks = vis.peaks;
        drop(vis);

        ui.horizontal(|ui| {
            let play_lbl = if matches!(status, PlaybackStatus::Stopped) { "▶" } else { "■" };
            if retro_button(ui, play_lbl, pal, false, Vec2::new(30.0, 28.0)).clicked() {
                self.toggle_play_stop();
            }
            let rec_active = self.recorder.lock().unwrap().is_recording();
            if retro_button(ui, "●", pal, rec_active, Vec2::new(30.0, 28.0)).clicked() {
                self.toggle_record_now();
            }

            // Mini VFD readout
            let (lcd_rect, _) = ui.allocate_exact_size(Vec2::new(330.0, 28.0), egui::Sense::hover());
            draw_bevel(ui.painter(), lcd_rect, pal, true, Some(pal.lcd_bg));
            let title_text = if !cur_stream_title.is_empty() {
                format!("{} — {}", st.short_name, cur_stream_title)
            } else {
                format!("{} — {}", st.short_name, cur_program_title)
            };
            ui.painter().text(
                Pos2::new(lcd_rect.left() + 6.0, lcd_rect.center().y),
                egui::Align2::LEFT_CENTER,
                scrolling_slice(&title_text, 44, time_sec),
                egui::FontId::monospace(11.5),
                pal.lcd_fg,
            );

            draw_vfd_spectrum(ui, &spec, &peaks, pal, Vec2::new(140.0, 28.0));

            if retro_button(ui, "🗖 Повний", pal, false, Vec2::new(82.0, 28.0)).clicked() {
                self.compact_mode = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(860.0, 690.0)));
            }
        });
    }
    fn handle_screenshot_capture(&mut self, ctx: &egui::Context) {
        let Some(dir) = self.capture_dir.clone() else {
            return;
        };
        let mut saved = false;
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Screenshot { image, .. } = ev {
                    let _ = std::fs::create_dir_all(&dir);
                    let fname = match self.capture_step {
                        0 => "screen_radiotochka.png",
                        1 => "screen_newyear.png",
                        2 => "screen_geocities.png",
                        _ => "screen_chromecast.png",
                    };
                    let path = dir.join(fname);
                    let w = image.width() as u32;
                    let h = image.height() as u32;
                    let rgba: Vec<u8> = image
                        .pixels
                        .iter()
                        .flat_map(|c| [c.r(), c.g(), c.b(), c.a()])
                        .collect();
                    let _ = image::save_buffer(&path, &rgba, w, h, image::ColorType::Rgba8);
                    saved = true;
                }
            }
        });

        if saved {
            self.capture_requested = false;
            self.capture_step += 1;
            self.capture_last_switch = Instant::now();
            match self.capture_step {
                1 => {
                    self.settings.theme = ThemeMode::NewYear1998;
                    self.settings.garland_enabled = true;
                    self.settings.snow_enabled = true;
                    self.settings.analog_dsp = false;
                    self.active_tab = BottomTab::CoolPanel;
                    self.start_station(2); // Радіо Промінь
                }
                2 => {
                    self.settings.theme = ThemeMode::GeoCities1997;
                    self.settings.garland_enabled = false;
                    self.settings.snow_enabled = false;
                    self.settings.geocities_enabled = true;
                    self.active_tab = BottomTab::ScheduleAndTimer;
                    self.start_station(1); // Українське Радіо
                }
                3 => {
                    self.settings.theme = ThemeMode::RadioTochka95;
                    self.settings.garland_enabled = true;
                    self.settings.snow_enabled = false;
                    self.active_tab = BottomTab::Chromecast;
                }
                _ => {
                    self.engine.stop();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            return;
        }

        let wait_secs = if self.capture_step == 0 { 4 } else { 3 };
        if !self.capture_requested && self.capture_last_switch.elapsed() >= Duration::from_secs(wait_secs) {
            self.capture_requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
    }
}

impl eframe::App for RadiotochkaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(33));
        self.tick_timers_and_tray(ctx);
        self.handle_screenshot_capture(ctx);

        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            self.fullscreen = !self.fullscreen;
            if self.fullscreen {
                self.compact_mode = false;
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        } else if self.fullscreen && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.fullscreen = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }

        let time_sec = self.start_instant.elapsed().as_secs_f64();
        let pal = get_palette(self.settings.theme);
        if self.last_styled_theme != Some(self.settings.theme) {
            apply_win95_style(ctx, self.settings.theme);
            self.last_styled_theme = Some(self.settings.theme);
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.bg).inner_margin(6.0))
            .show(ctx, |ui| {
                // Outer 90s Win95/Radio-Tochka frame
                let outer_rect = ui.max_rect();
                draw_bevel(ui.painter(), outer_rect, pal, false, Some(pal.panel));

                if self.compact_mode {
                    self.draw_compact_mode(ctx, ui, pal, time_sec);
                    return;
                }

                // 1. Classic 90s Title Header + Theme & Toggle Bar
                let lang = self.settings.lang;
                let title_rect = Rect::from_min_size(
                    outer_rect.min + Vec2::new(4.0, 4.0),
                    Vec2::new(outer_rect.width() - 8.0, 24.0),
                );
                ui.painter().rect_filled(title_rect, 0.0, pal.title_bar);
                ui.painter().text(
                    Pos2::new(title_rect.left() + 8.0, title_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    format!(
                        "{} v{} • {}",
                        tr(lang, "📻 РАДІО-ТОЧКА 95", "📻 РАДИО-ТОЧКА 95"),
                        env!("CARGO_PKG_VERSION"),
                        tr(lang, "СУСПІЛЬНЕ РАДІО", "СУСПІЛЬНЕ РАДИО")
                    ),
                    egui::FontId::proportional(12.5),
                    pal.title_text,
                );
                ui.painter().text(
                    Pos2::new(title_rect.right() - 8.0, title_rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    Local::now().format("%d.%m.%Y  %H:%M:%S").to_string(),
                    egui::FontId::monospace(11.0),
                    pal.title_text,
                );
                ui.add_space(26.0);

                // Clean Top Skin, Language & Quick-Access Bar (all detailed toggles live neatly in Settings!)
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(tr(lang, "Стиль:", "Стиль:")).size(11.5).strong());
                    for mode in [
                        ThemeMode::RadioTochka95,
                        ThemeMode::NewYear1998,
                        ThemeMode::GeoCities1997,
                    ] {
                        let active = self.settings.theme == mode;
                        let lbl = match (mode, lang) {
                            (ThemeMode::RadioTochka95, Lang::Ru) => "Радио-Точка 1995",
                            (ThemeMode::NewYear1998, Lang::Ru) => "Новогодняя 1998",
                            (ThemeMode::GeoCities1997, _) => "GeoCities / Win95",
                            _ => mode.label(),
                        };
                        if retro_button(ui, lbl, pal, active, Vec2::new(136.0, 22.0)).clicked() {
                            self.settings.theme = mode;
                            if mode == ThemeMode::NewYear1998 {
                                self.settings.garland_enabled = true;
                                self.settings.snow_enabled = true;
                            }
                            self.save_settings();
                        }
                    }

                    ui.separator();
                    let dsp_lbl = if self.settings.analog_dsp {
                        tr(lang, "🔊 DSP: РАДІОТОЧКА", "🔊 DSP: РАДИОТОЧКА")
                    } else {
                        "🔊 HI-FI 192K"
                    };
                    if retro_button(ui, dsp_lbl, pal, self.settings.analog_dsp, Vec2::new(118.0, 22.0)).clicked() {
                        self.settings.analog_dsp = !self.settings.analog_dsp;
                        self.engine
                            .radio_tochka_dsp
                            .store(self.settings.analog_dsp, std::sync::atomic::Ordering::Relaxed);
                        self.save_settings();
                    }

                    let hist_count = self.metadata.history.lock().unwrap().len();
                    let hist_btn_lbl = format!(
                        "📜 {} ({})",
                        tr(lang, "Історія", "История"),
                        hist_count
                    );
                    if retro_button(ui, &hist_btn_lbl, pal, self.show_history_window, Vec2::new(102.0, 22.0)).clicked() {
                        self.show_history_window = !self.show_history_window;
                    }

                    if retro_button(
                        ui,
                        tr(lang, "⚙ Налаштування", "⚙ Настройки"),
                        pal,
                        self.active_tab == BottomTab::SettingsAndUpdate,
                        Vec2::new(108.0, 22.0),
                    )
                    .clicked()
                    {
                        self.active_tab = BottomTab::SettingsAndUpdate;
                    }

                    let lang_btn = match lang {
                        Lang::Uk => "🇺🇦 УКР",
                        Lang::Ru => "🇷🇺 РУС",
                    };
                    if retro_button(ui, lang_btn, pal, false, Vec2::new(62.0, 22.0)).clicked() {
                        self.settings.lang = if lang == Lang::Uk {
                            self.settings.show_ru_independent = true;
                            Lang::Ru
                        } else {
                            Lang::Uk
                        };
                        self.save_settings();
                    }

                    let fs_lbl = if self.fullscreen {
                        tr(lang, "🗗 Вікно (F11)", "🗗 Окно (F11)")
                    } else {
                        tr(lang, "⛶ Повний екран", "⛶ Полный экран")
                    };
                    if retro_button(ui, fs_lbl, pal, self.fullscreen, Vec2::new(112.0, 22.0)).clicked() {
                        self.fullscreen = !self.fullscreen;
                        if self.fullscreen {
                            self.compact_mode = false;
                        }
                        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
                    }

                    if !self.fullscreen
                        && retro_button(
                            ui,
                            tr(lang, "➖ Шторка", "➖ Шторка"),
                            pal,
                            false,
                            Vec2::new(68.0, 22.0),
                        )
                        .clicked()
                    {
                        self.compact_mode = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(660.0, 86.0)));
                    }
                });

                // 2. Retro Neon Christmas Garland + Optional New Year Countdown
                if self.settings.garland_enabled || self.settings.theme == ThemeMode::NewYear1998 {
                    draw_neon_garland(ui, time_sec, self.garland_pattern);
                } else if self.settings.theme == ThemeMode::GeoCities1997 {
                    draw_rainbow_hr(ui);
                }
                if self.settings.new_year_countdown {
                    ui.add_space(2.0);
                    draw_new_year_countdown(ui, pal, time_sec, self.settings.lang == Lang::Ru);
                }

                // 3. Main Hardware Deck ("Радіо-точка" Speaker + Cover + VFD + Knobs)
                let (spectrum, peaks, waveform, vu_l, vu_r, bitrate) = {
                    let v = self.engine.visuals.lock().unwrap();
                    (v.spectrum, v.peaks, v.waveform, v.vu_left, v.vu_right, v.bitrate_kbps)
                };
                let status = self.engine.status.lock().unwrap().clone();
                let (meta_stream_title, meta_program_title, meta_cover_tag) = {
                    let cur = self.metadata.current.lock().unwrap();
                    (
                        cur.stream_title.clone(),
                        cur.program_title.clone(),
                        cur.cover_source_tag.clone(),
                    )
                };
                let station = self.current_station();

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    // LEFT: Physical "Радіо-точка" Speaker Grille + Power LED + Rotary Knob + VU Meter
                    ui.vertical(|ui| {
                        ui.set_width(196.0);
                        draw_speaker_grille(
                            ui,
                            pal,
                            (vu_l + vu_r) * 0.5,
                            Vec2::new(192.0, 114.0),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            // Glowing Neon Power Bulb ("МЕРЕЖА 30В") + Rotary Volume Knob
                            ui.vertical(|ui| {
                                ui.set_width(86.0);
                                let is_on = !matches!(status, PlaybackStatus::Stopped);
                                let (led_r, _) = ui.allocate_exact_size(Vec2::new(82.0, 24.0), egui::Sense::hover());
                                draw_bevel(ui.painter(), led_r, pal, true, Some(Color32::from_rgb(30, 24, 20)));
                                let bulb_pos = Pos2::new(led_r.left() + 14.0, led_r.center().y);
                                let bulb_col = if is_on {
                                    Color32::from_rgb(255, 70, 25)
                                } else {
                                    Color32::from_rgb(70, 20, 15)
                                };
                                if is_on {
                                    ui.painter().circle_filled(
                                        bulb_pos,
                                        9.0,
                                        Color32::from_rgba_unmultiplied(255, 80, 20, 75),
                                    );
                                }
                                ui.painter().circle_filled(bulb_pos, 5.0, bulb_col);
                                ui.painter().text(
                                    Pos2::new(led_r.left() + 26.0, led_r.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    "МЕРЕЖА",
                                    egui::FontId::monospace(10.0),
                                    Color32::from_rgb(245, 220, 170),
                                );

                                ui.add_space(4.0);
                                let mut muted = self.engine.muted.load(std::sync::atomic::Ordering::Relaxed);
                                let m_lbl = if muted { "🔇 ТИХО" } else { "🔊 ЗВУК" };
                                if retro_button(ui, m_lbl, pal, muted, Vec2::new(82.0, 24.0)).clicked() {
                                    muted = !muted;
                                    self.engine.muted.store(muted, std::sync::atomic::Ordering::Relaxed);
                                }
                            });

                            let mut vol = self.settings.volume;
                            if draw_rotary_knob(ui, &mut vol, pal, "ГУЧН.") {
                                self.settings.volume = vol;
                                self.engine.set_volume(vol);
                                self.save_settings();
                            }
                        });
                        ui.add_space(3.0);
                        draw_analog_vu(ui, vu_l, vu_r, pal, Vec2::new(192.0, 44.0));
                    });

                    ui.add_space(6.0);

                    // RIGHT: Jewel Case Cover + VFD Display + Spectrum + Station Push-Buttons
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                self.draw_cover_jewel_case(ui, ctx, pal);
                                ui.label(
                                    egui::RichText::new(&meta_cover_tag)
                                        .size(10.0)
                                        .color(pal.muted_text),
                                );
                            });

                            ui.add_space(6.0);

                            // VFD / Winamp Main Display
                            ui.vertical(|ui| {
                                let avail_w = ui.available_width().max(320.0);
                                let (lcd_rect, _) =
                                    ui.allocate_exact_size(Vec2::new(avail_w, 92.0), egui::Sense::hover());
                                draw_bevel(ui.painter(), lcd_rect, pal, true, Some(pal.lcd_bg));

                                // Top status line
                                let st_badge = match &status {
                                    PlaybackStatus::Playing => "● В ЕФІРІ",
                                    PlaybackStatus::Connecting => "◌ ПІДКЛЮЧЕННЯ...",
                                    PlaybackStatus::Stopped => "■ ЗУПИНЕНО",
                                    PlaybackStatus::Error(e) => e.as_str(),
                                };
                                let dsp_tag = if self.settings.analog_dsp {
                                    "РАДІОТОЧКА DSP"
                                } else {
                                    "HI-FI STEREO"
                                };
                                let lcd_painter = ui.painter().with_clip_rect(lcd_rect.shrink(4.0));
                                lcd_painter.text(
                                    Pos2::new(lcd_rect.left() + 8.0, lcd_rect.top() + 8.0),
                                    egui::Align2::LEFT_TOP,
                                    format!("{}   |   {} kbps   |   {}", st_badge, bitrate, dsp_tag),
                                    egui::FontId::monospace(10.5),
                                    pal.lcd_amber,
                                );

                                // Main Song / Track Marquee
                                let main_line = if !meta_stream_title.is_empty() {
                                    meta_stream_title.clone()
                                } else if !meta_program_title.is_empty() {
                                    meta_program_title.clone()
                                } else {
                                    station.tagline.to_string()
                                };
                                let scrolled = scrolling_slice(&main_line, 44, time_sec);
                                lcd_painter.text(
                                    Pos2::new(lcd_rect.left() + 8.0, lcd_rect.top() + 28.0),
                                    egui::Align2::LEFT_TOP,
                                    scrolled,
                                    egui::FontId::monospace(14.5),
                                    pal.lcd_fg,
                                );

                                // Subline: Station & Current Program
                                let prog_line = if !meta_program_title.is_empty() {
                                    format!(
                                        "{} ({}) — Передача: {}",
                                        station.full_name, station.frequency_dial, meta_program_title
                                    )
                                } else {
                                    format!("{} ({})", station.full_name, station.frequency_dial)
                                };
                                lcd_painter.text(
                                    Pos2::new(lcd_rect.left() + 8.0, lcd_rect.top() + 55.0),
                                    egui::Align2::LEFT_TOP,
                                    scrolling_slice(&prog_line, 56, time_sec * 0.7),
                                    egui::FontId::monospace(10.5),
                                    Color32::from_rgb(160, 230, 180),
                                );

                                // Recording / Cast Status Line inside VFD
                                let rec_line = {
                                    let rec = self.recorder.lock().unwrap();
                                    match &rec.state {
                                        RecordingState::RecordingNow {
                                            bytes_written,
                                            started_at,
                                            ..
                                        }
                                        | RecordingState::RecordingNext {
                                            bytes_written,
                                            started_at,
                                            ..
                                        } => {
                                            let sec = started_at.elapsed().as_secs();
                                            format!(
                                                "● REC {:02}:{:02} ({:.1} КБ)",
                                                sec / 60,
                                                sec % 60,
                                                *bytes_written as f64 / 1024.0
                                            )
                                        }
                                        RecordingState::ArmedForNext { .. } => {
                                            "⏭ ОЧІКУВАННЯ НАСТУПНОЇ ПІСНІ ДЛЯ ЗАПИСУ...".to_string()
                                        }
                                        RecordingState::Idle => {
                                            let cast_st = self.chromecast.status.lock().unwrap().clone();
                                            match cast_st {
                                                CastStatus::Casting { device_name, .. } => {
                                                    format!("📺 CHROMECAST: {}", device_name)
                                                }
                                                _ => "ГОТОВО ДО ЗАПИСУ ТА ТРАНСЛЯЦІЇ".to_string(),
                                            }
                                        }
                                    }
                                };
                                lcd_painter.text(
                                    Pos2::new(lcd_rect.left() + 8.0, lcd_rect.top() + 73.0),
                                    egui::Align2::LEFT_TOP,
                                    rec_line,
                                    egui::FontId::monospace(10.5),
                                    Color32::from_rgb(255, 130, 100),
                                );

                                ui.add_space(4.0);
                                draw_vfd_spectrum(ui, &spectrum, &peaks, pal, Vec2::new(avail_w, 46.0));
                            });
                        });

                        ui.add_space(5.0);

                        // Analog Frequency Tuning Scale Strip
                        let dial_w = ui.available_width();
                        let (dial_rect, _) =
                            ui.allocate_exact_size(Vec2::new(dial_w, 22.0), egui::Sense::hover());
                        draw_bevel(
                            ui.painter(),
                            dial_rect,
                            pal,
                            true,
                            Some(Color32::from_rgb(248, 236, 198)),
                        );
                        for i in 0..STATIONS.len() {
                            let fx = dial_rect.left()
                                + 34.0
                                + (i as f32 / (STATIONS.len() - 1).max(1) as f32)
                                    * (dial_rect.width() - 68.0);
                            ui.painter().line_segment(
                                [Pos2::new(fx, dial_rect.top() + 2.0), Pos2::new(fx, dial_rect.bottom() - 2.0)],
                                Stroke::new(1.0, Color32::from_rgb(90, 72, 50)),
                            );
                            ui.painter().text(
                                Pos2::new(fx, dial_rect.center().y),
                                egui::Align2::CENTER_CENTER,
                                STATIONS[i].number_label,
                                egui::FontId::monospace(10.0),
                                Color32::from_rgb(50, 36, 20),
                            );
                        }
                        let needle_x = dial_rect.left()
                            + 34.0
                            + (self.settings.station_idx as f32 / (STATIONS.len() - 1).max(1) as f32)
                                * (dial_rect.width() - 68.0);
                        ui.painter().line_segment(
                            [
                                Pos2::new(needle_x, dial_rect.top() + 1.0),
                                Pos2::new(needle_x, dial_rect.bottom() - 1.0),
                            ],
                            Stroke::new(3.0, Color32::from_rgb(220, 24, 24)),
                        );

                        ui.add_space(4.0);

                        // Physical Station Preset Push-Buttons
                        ui.horizontal_wrapped(|ui| {
                            for (idx, st) in STATIONS.iter().enumerate() {
                                if st.is_ru_independent && !self.settings.show_ru_independent {
                                    continue;
                                }
                                let selected = idx == self.settings.station_idx;
                                let lbl = format!("[{}] {}", st.number_label, st.short_name);
                                if retro_button(ui, &lbl, pal, selected, Vec2::new(104.0, 24.0))
                                    .clicked()
                                {
                                    self.start_station(idx);
                                }
                            }
                        });

                        ui.add_space(4.0);

                        // Transport & Recording Controls
                        let (is_rec, is_armed) = {
                            let r = self.recorder.lock().unwrap();
                            (r.is_recording(), r.is_armed())
                        };
                        ui.horizontal_wrapped(|ui| {
                            let is_playing = !matches!(status, PlaybackStatus::Stopped);
                            if retro_button(
                                ui,
                                tr(lang, "▶ ГРАТИ", "▶ ИГРАТЬ"),
                                pal,
                                is_playing,
                                Vec2::new(82.0, 28.0),
                            )
                            .clicked()
                            {
                                self.start_station(self.settings.station_idx);
                            }
                            if retro_button(ui, "■ СТОП", pal, !is_playing, Vec2::new(72.0, 28.0))
                                .clicked()
                            {
                                self.engine.stop();
                            }

                            ui.separator();

                            let rec_btn_lbl = if is_rec {
                                tr(lang, "⏹ СТОП ЗАПИС", "⏹ СТОП ЗАПИСЬ")
                            } else {
                                tr(lang, "● ЗАПИСАТИ ПІСНЮ", "● ЗАПИСАТЬ ПЕСНЮ")
                            };
                            if retro_button(ui, rec_btn_lbl, pal, is_rec, Vec2::new(136.0, 28.0))
                                .clicked()
                            {
                                self.toggle_record_now();
                            }

                            let next_lbl = if is_armed {
                                tr(lang, "⏳ ЧЕКАЮ НАСТУПНУ (СКАС.)", "⏳ ЖДУ СЛЕДУЮЩУЮ (ОТМ.)")
                            } else {
                                tr(lang, "⏭ ЗАПИСАТИ НАСТУПНУ", "⏭ ЗАПИСАТЬ СЛЕДУЮЩУЮ")
                            };
                            if retro_button(ui, next_lbl, pal, is_armed, Vec2::new(165.0, 28.0))
                                .clicked()
                            {
                                self.toggle_arm_next_song();
                            }

                            if ui
                                .checkbox(
                                    &mut self.settings.stop_after_next_song,
                                    tr(lang, "Автостоп після пісні", "Автостоп после песни"),
                                )
                                .changed()
                            {
                                self.recorder
                                    .lock()
                                    .unwrap()
                                    .set_stop_after_song(self.settings.stop_after_next_song);
                                self.save_settings();
                            }
                        });
                    });
                });

                // Toast Notification Strip
                if let Some((msg, when)) = &self.status_toast {
                    if when.elapsed() < Duration::from_secs(6) {
                        ui.add_space(2.0);
                        ui.label(
                            egui::RichText::new(format!("💬 {msg}"))
                                .size(11.5)
                                .strong()
                                .color(pal.accent),
                        );
                    }
                }

                ui.add_space(4.0);

                // 5. Win95 Folder Tabs (Spacious Lower Deck!)
                ui.horizontal_wrapped(|ui| {
                    for (tab, lbl) in [
                        (
                            BottomTab::CoolPanel,
                            tr(lang, "✨ Панель крутості", "✨ Панель крутости"),
                        ),
                        (
                            BottomTab::FeaturePhone,
                            tr(lang, "📱 Кнопковий телефон", "📱 Кнопочный телефон"),
                        ),
                        (BottomTab::Chromecast, "📺 Chromecast"),
                        (BottomTab::Recordings, tr(lang, "💾 Записи", "💾 Записи")),
                        (
                            BottomTab::ScheduleAndTimer,
                            tr(lang, "📻 Програма", "📻 Программа"),
                        ),
                        (
                            BottomTab::SettingsAndUpdate,
                            tr(lang, "⚙ Налаштування / Еквалайзер", "⚙ Настройки / Эквалайзер"),
                        ),
                    ] {
                        let active = self.active_tab == tab;
                        if retro_button(ui, lbl, pal, active, Vec2::new(134.0, 24.0)).clicked() {
                            self.active_tab = tab;
                            if tab == BottomTab::Chromecast
                                && self.chromecast.devices.lock().unwrap().is_empty()
                            {
                                self.chromecast.scan_lan();
                            } else if tab == BottomTab::FeaturePhone {
                                self.phone_drives = detect_phone_storage_roots();
                            } else if tab == BottomTab::ScheduleAndTimer {
                                let empty = self.metadata.current.lock().unwrap().schedule.is_empty();
                                if empty {
                                    let st = self.current_station();
                                    self.metadata.refresh_station_metadata(
                                        st.id.to_string(),
                                        st.metadata_source,
                                        st.full_name.to_string(),
                                        st.short_name.to_string(),
                                        st.fallback_cover_url.to_string(),
                                        Some(Arc::clone(&self.recorder)),
                                    );
                                }
                            }
                        }
                    }
                });

                let tab_area = ui.available_rect_before_wrap();
                draw_bevel(ui.painter(), tab_area, pal, true, Some(pal.panel));
                ui.scope_builder(egui::UiBuilder::new().max_rect(tab_area.shrink(6.0)), |ui| {
                    match self.active_tab {
                        BottomTab::CoolPanel => self.ui_cool_panel_tab(
                            ui,
                            ctx,
                            pal,
                            time_sec,
                            &status,
                            &station.full_name,
                            &meta_stream_title,
                            &spectrum,
                            &peaks,
                            &waveform,
                            vu_l,
                            vu_r,
                        ),
                        BottomTab::FeaturePhone => self.ui_feature_phone_tab(ui, pal, time_sec),
                        BottomTab::Chromecast => self.ui_chromecast_tab(ui, pal),
                        BottomTab::Recordings => self.ui_recordings_tab(ui, pal),
                        BottomTab::ScheduleAndTimer => self.ui_schedule_tab(ui, pal),
                        BottomTab::SettingsAndUpdate => self.ui_settings_tab(ui, ctx, pal),
                    }
                });

                // Optional gentle pixel snowfall overlay on top!
                if self.settings.snow_enabled || self.settings.theme == ThemeMode::NewYear1998 {
                    draw_pixel_snow(ui.painter(), outer_rect, time_sec);
                }
            });

        // Collapsible / Floating Track & Broadcast History Drawer (hidden until needed!)
        self.ui_history_window(ctx, pal);
    }

}

impl RadiotochkaApp {
    #[allow(clippy::too_many_arguments)]
    fn ui_cool_panel_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        pal: Palette,
        time_sec: f64,
        status: &PlaybackStatus,
        station_name: &str,
        track_title: &str,
        spectrum: &[f32; 20],
        peaks: &[f32; 20],
        waveform: &[f32; 96],
        vu_l: f32,
        vu_r: f32,
    ) {
        let lang = self.settings.lang;
        let is_playing = !matches!(status, PlaybackStatus::Stopped);
        let is_rec_or_armed = {
            let r = self.recorder.lock().unwrap();
            r.is_recording() || r.is_armed()
        };
        let is_casting = matches!(
            *self.chromecast.status.lock().unwrap(),
            CastStatus::Casting { .. }
        );

        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(tr(lang, "🎨 Панель:", "🎨 Панель:"))
                    .strong()
                    .size(11.5),
            );
            for (idx, lbl) in [
                (0u8, tr(lang, "🎬 Відео-Гіфки", "🎬 Видео-Гифки")),
                (1u8, tr(lang, "🌊 Осцилограф + Спектр", "🌊 Осциллограф + Спектр")),
                (2u8, tr(lang, "🌐 GeoCities 90s", "🌐 GeoCities 90s")),
                (3u8, tr(lang, "🔥 Камін & Аналог VU", "🔥 Камин & Аналог VU")),
            ] {
                let active = self.settings.visualizer_style == idx;
                if retro_button(ui, lbl, pal, active, Vec2::new(118.0, 22.0)).clicked() {
                    self.settings.visualizer_style = idx;
                    self.save_settings();
                }
            }

            ui.separator();
            let eq_txt = if self.settings.eq.enabled {
                tr(lang, "🎛 EQ: УВІМКН.", "🎛 EQ: ВКЛ.")
            } else {
                "🎛 EQ: OFF"
            };
            if retro_button(ui, eq_txt, pal, self.settings.eq.enabled, Vec2::new(82.0, 22.0)).clicked() {
                self.active_tab = BottomTab::SettingsAndUpdate;
                self.settings_tab = SettingsSubTab::Equalizer;
            }
            if retro_button(
                ui,
                tr(lang, "📂 Папка GIF", "📂 Папка GIF"),
                pal,
                false,
                Vec2::new(82.0, 22.0),
            )
            .clicked()
            {
                let _ = std::fs::create_dir_all(&self.gifs_dir);
                let _ = open::that(&self.gifs_dir);
            }
            if retro_button(ui, "🔄 GIF", pal, false, Vec2::new(54.0, 22.0)).clicked() {
                let count = if let Some(gifs) = &mut self.gifs {
                    gifs.reload_custom(ctx, &self.gifs_dir);
                    Some(gifs.custom_gifs.len())
                } else {
                    None
                };
                if let Some(n) = count {
                    self.set_toast(format!(
                        "{}: {}",
                        tr(lang, "Оновлено власні GIF", "Обновлены свои GIF"),
                        n
                    ));
                }
            }
        });

        // When on Real Video-GIFs mode (0), show rich scene selector strip!
        if self.settings.visualizer_style == 0 {
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(tr(lang, "Сцена:", "Сцена:"))
                        .size(11.0)
                        .strong(),
                );
                let scene_labels = [
                    tr(lang, "🤖 Кібер-ПК", "🤖 Кибер-ПК"),
                    tr(lang, "☃ Зимове Кафе", "☃ Зимнее Кафе"),
                    tr(lang, "🌙 Нічна Кімната", "🌙 Ночная Комната"),
                    tr(lang, "🌸 Міст", "🌸 Мост"),
                    tr(lang, "🌧 Неоновий Дощ", "🌧 Неоновый Дождь"),
                    tr(lang, "🎧 Стрімер", "🎧 Стример"),
                ];
                for (i, lbl) in scene_labels.iter().enumerate() {
                    let active = self.settings.video_gif_idx == i;
                    if retro_button(ui, lbl, pal, active, Vec2::new(96.0, 20.0)).clicked() {
                        self.settings.video_gif_idx = i;
                        self.save_settings();
                    }
                }
                if let Some(gifs) = &self.gifs {
                    let base_count = scene_labels.len();
                    for (ci, (cname, _)) in gifs.custom_gifs.iter().enumerate() {
                        let idx = base_count + ci;
                        let short: String = cname.chars().take(12).collect();
                        let active = self.settings.video_gif_idx == idx;
                        if retro_button(ui, &format!("🎞 {short}"), pal, active, Vec2::new(90.0, 20.0)).clicked() {
                            self.settings.video_gif_idx = idx;
                            self.save_settings();
                        }
                    }
                }
                if ui
                    .checkbox(
                        &mut self.settings.video_gif_overlay,
                        tr(lang, "📊 Спектр поверх відео", "📊 Спектр поверх видео"),
                    )
                    .changed()
                {
                    self.save_settings();
                }
            });
        }

        ui.add_space(4.0);
        let stage_rect = ui.available_rect_before_wrap();
        if stage_rect.height() < 60.0 || stage_rect.width() < 120.0 {
            return;
        }
        let stage_bg = match self.settings.visualizer_style {
            0 => Color32::from_rgb(8, 10, 16),
            2 => Color32::from_rgb(16, 12, 36),
            3 => Color32::from_rgb(30, 18, 12),
            _ => pal.lcd_bg,
        };
        draw_bevel(ui.painter(), stage_rect, pal, true, Some(stage_bg));
        let inner = stage_rect.shrink(6.0);
        let painter = ui.painter().with_clip_rect(inner);
        let bass = (spectrum[0] + spectrum[1] + spectrum[2]) / 3.0;

        match self.settings.visualizer_style {
            // 0: REAL ANIMATED VIDEO-GIFS STAGE (+ Optional Live VFD Spectrum Overlay!)
            0 => {
                let mut rendered_tex: Option<(egui::TextureId, [f32; 2])> = None;
                if let Some(gifs) = &mut self.gifs {
                    let builtins = GeoGifId::VIDEO_SCENES;
                    if self.settings.video_gif_idx < builtins.len() {
                        if let Some(g) = gifs.get_mut(builtins[self.settings.video_gif_idx]) {
                            rendered_tex = Some(g.current_texture(true));
                        }
                    } else {
                        let c_idx = self.settings.video_gif_idx - builtins.len();
                        if let Some((_, g)) = gifs.custom_gifs.get_mut(c_idx) {
                            rendered_tex = Some(g.current_texture(true));
                        }
                    }
                    if rendered_tex.is_none() {
                        if let Some(g) = gifs.get_mut(GeoGifId::VideoRobo) {
                            rendered_tex = Some(g.current_texture(true));
                        }
                    }
                }

                if let Some((tid, [gw, gh])) = rendered_tex {
                    // Aspect-fit/cover crisp pixel/video frame inside stage
                    let avail_w = inner.width().max(1.0);
                    let avail_h = inner.height().max(1.0);
                    let scale = (avail_w / gw.max(1.0)).min(avail_h / gh.max(1.0));
                    let dw = gw * scale;
                    let dh = gh * scale;
                    let img_rect = Rect::from_center_size(inner.center(), Vec2::new(dw, dh));
                    painter.image(
                        tid,
                        img_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    painter.rect_stroke(
                        img_rect,
                        0.0,
                        Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 255, 255, 40)),
                        egui::StrokeKind::Inside,
                    );
                }

                if self.settings.video_gif_overlay {
                    let bar_h = 34.0_f32.min(inner.height() * 0.35);
                    let hud_rect = Rect::from_min_max(
                        Pos2::new(inner.left(), inner.bottom() - bar_h),
                        inner.max,
                    );
                    painter.rect_filled(hud_rect, 0.0, Color32::from_rgba_unmultiplied(6, 10, 14, 195));

                    let spec_w = (hud_rect.width() * 0.42).min(240.0);
                    let bw = spec_w / 20.0;
                    for i in 0..20 {
                        let val = spectrum[i].clamp(0.0, 1.0);
                        let h = (val * (bar_h - 8.0)).max(2.0);
                        let x0 = hud_rect.left() + 8.0 + i as f32 * bw;
                        let col = if val > 0.72 {
                            Color32::from_rgb(255, 85, 50)
                        } else {
                            pal.lcd_fg
                        };
                        painter.rect_filled(
                            Rect::from_min_size(Pos2::new(x0, hud_rect.bottom() - 4.0 - h), Vec2::new((bw - 2.0).max(2.0), h)),
                            0.0,
                            col,
                        );
                    }

                    let live_lbl = if track_title.is_empty() {
                        station_name
                    } else {
                        track_title
                    };
                    painter.text(
                        Pos2::new(hud_rect.left() + spec_w + 18.0, hud_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        scrolling_slice(&format!("♪ {} — {} ♪", station_name, live_lbl), 56, time_sec),
                        egui::FontId::monospace(11.5),
                        pal.lcd_fg,
                    );
                }
            }

            // 1: CRT Oscilloscope + Big Spectrum Analyzer + VU Bars
            1 => {
                let mid = (spectrum[7] + spectrum[8] + spectrum[9]) / 3.0;
                let high = (spectrum[14] + spectrum[15] + spectrum[16]) / 3.0;
                // CRT phosphor grid
                let grid_col = Color32::from_rgba_unmultiplied(80, 190, 110, 32);
                let cols = 12;
                let rows = 6;
                for c in 1..cols {
                    let x = inner.left() + inner.width() * (c as f32 / cols as f32);
                    painter.line_segment([Pos2::new(x, inner.top()), Pos2::new(x, inner.bottom())], Stroke::new(1.0, grid_col));
                }
                for r in 1..rows {
                    let y = inner.top() + inner.height() * (r as f32 / rows as f32);
                    painter.line_segment([Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)], Stroke::new(1.0, grid_col));
                }

                // Upper half: Neon Spectrum Bars
                let spec_rect = Rect::from_min_max(
                    Pos2::new(inner.left() + 4.0, inner.top() + 20.0),
                    Pos2::new(inner.right() - 4.0, inner.top() + inner.height() * 0.56),
                );
                let bw = (spec_rect.width() / 20.0).max(6.0);
                for i in 0..20 {
                    let val = spectrum[i].clamp(0.0, 1.0);
                    let pk = peaks[i].clamp(0.0, 1.0);
                    let x0 = spec_rect.left() + i as f32 * bw + 2.0;
                    let w = (bw - 4.0).max(3.0);
                    let h = val * spec_rect.height();
                    let segs = (h / 5.0).max(1.0) as i32;
                    for s in 0..segs {
                        let y = spec_rect.bottom() - (s as f32 + 1.0) * 5.0;
                        if y < spec_rect.top() {
                            break;
                        }
                        let ratio = (spec_rect.bottom() - y) / spec_rect.height().max(1.0);
                        let col = if ratio > 0.78 {
                            Color32::from_rgb(255, 70, 50)
                        } else if ratio > 0.45 {
                            Color32::from_rgb(255, 210, 60)
                        } else {
                            pal.lcd_fg
                        };
                        painter.rect_filled(Rect::from_min_size(Pos2::new(x0, y), Vec2::new(w, 3.5)), 0.0, col);
                    }
                    let py = spec_rect.bottom() - pk * spec_rect.height();
                    painter.rect_filled(Rect::from_min_size(Pos2::new(x0, py.max(spec_rect.top())), Vec2::new(w, 2.5)), 0.0, Color32::WHITE);
                }

                // Lower half: Real Live CRT Oscilloscope trace
                let scope_top = inner.top() + inner.height() * 0.60;
                let scope_bot = inner.bottom() - 22.0;
                let mid_y = (scope_top + scope_bot) * 0.5;
                let amp = (scope_bot - scope_top) * 0.44;
                let mut pts = Vec::with_capacity(waveform.len());
                for (i, &w) in waveform.iter().enumerate() {
                    let x = inner.left() + (i as f32 / (waveform.len() - 1) as f32) * inner.width();
                    let synthetic = if !is_playing {
                        0.0
                    } else if w.abs() < 0.002 {
                        ((time_sec * 8.0 + i as f64 * 0.25).sin() as f32) * bass * 0.35
                    } else {
                        w
                    };
                    let y = (mid_y - synthetic * amp * 1.4).clamp(scope_top, scope_bot);
                    pts.push(Pos2::new(x, y));
                }
                if pts.len() >= 2 {
                    painter.add(egui::Shape::line(pts.clone(), Stroke::new(4.0, Color32::from_rgba_unmultiplied(pal.lcd_fg.r(), pal.lcd_fg.g(), pal.lcd_fg.b(), 60))));
                    painter.add(egui::Shape::line(pts, Stroke::new(1.8, pal.lcd_fg)));
                }

                // Header + Ticker strip inside CRT
                painter.text(
                    Pos2::new(inner.left() + 6.0, inner.top() + 8.0),
                    egui::Align2::LEFT_CENTER,
                    format!("CRT SCOPE 95 • {}  |  BASS:{:.0}% MID:{:.0}% HIGH:{:.0}%", station_name, bass * 100.0, mid * 100.0, high * 100.0),
                    egui::FontId::monospace(10.5),
                    pal.accent,
                );
                let live_lbl = if track_title.is_empty() { station_name } else { track_title };
                painter.text(
                    Pos2::new(inner.center().x, inner.bottom() - 10.0),
                    egui::Align2::CENTER_CENTER,
                    scrolling_slice(&format!("♪ {live_lbl} • РАДІО-ТОЧКА 95 ♪"), 72, time_sec),
                    egui::FontId::monospace(11.0),
                    pal.lcd_fg,
                );
            }

            // 2: Full GeoCities 90s Cyberspace Deck + Multi-GIF Gallery
            2 => {
                // Starfield + Perspective Cyber Grid Floor
                for s in 0..42 {
                    let seed = s as f64 * 17.31;
                    let sx = inner.left() + (((seed * 97.7 + time_sec * (8.0 + (s % 5) as f64 * 4.0)) as f32) % inner.width().max(1.0));
                    let sy = inner.top() + (((seed * 53.1) as f32) % (inner.height() * 0.58).max(1.0));
                    let tw = if ((time_sec * 4.0 + seed).sin()) > 0.2 { 2.0 } else { 1.2 };
                    painter.rect_filled(Rect::from_min_size(Pos2::new(sx, sy), Vec2::splat(tw)), 0.0, Color32::from_rgb(200, 230, 255));
                }
                let horizon = inner.top() + inner.height() * 0.62;
                let grid_col = Color32::from_rgb(190 + (bass * 60.0) as u8, 50, 220);
                painter.line_segment([Pos2::new(inner.left(), horizon), Pos2::new(inner.right(), horizon)], Stroke::new(1.5, grid_col));
                let cx = inner.center().x;
                for ray in -7..=7 {
                    let bx = cx + ray as f32 * (inner.width() * 0.14);
                    painter.line_segment([Pos2::new(cx + ray as f32 * 14.0, horizon), Pos2::new(bx, inner.bottom())], Stroke::new(1.0, grid_col));
                }
                for h_step in 1..=5 {
                    let frac = ((h_step as f32 / 5.0) + (time_sec as f32 * 0.45) % 0.2).fract();
                    let y = horizon + frac * frac * (inner.bottom() - horizon);
                    painter.line_segment([Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)], Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 240, 255, 130)));
                }

                // Render rich multi-row GeoCities GIF gallery + custom GIFs!
                ui.scope_builder(egui::UiBuilder::new().max_rect(inner.shrink(4.0)), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("🌐 GEOCITIES 1997 CYBER DECK • 100% PURE RETRO HTML VIBES!")
                                .monospace()
                                .strong()
                                .size(11.5)
                                .color(Color32::from_rgb(255, 230, 80)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!("VISITORS: {:06}", 19950 + (time_sec as u32 % 999)))
                                    .monospace()
                                    .size(11.0)
                                    .color(Color32::from_rgb(80, 255, 140)),
                            );
                        });
                    });
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if let Some(gifs) = &mut self.gifs {
                            gifs.show(ui, GeoGifId::OnAir, 1.55, is_playing);
                            ui.add_space(8.0);
                            gifs.show(ui, GeoGifId::SpinningCd, 1.35, is_playing);
                            ui.add_space(8.0);
                            gifs.show(ui, GeoGifId::DancingNotes, 1.5, is_playing);
                            ui.add_space(8.0);
                            gifs.show(ui, GeoGifId::CassetteRec, 1.35, is_rec_or_armed || is_playing);
                            ui.add_space(8.0);
                            gifs.show(ui, GeoGifId::ChristmasTree, 1.05, true);
                            ui.add_space(8.0);
                            gifs.show(ui, GeoGifId::GarlandLights, 1.45, true);
                            ui.add_space(8.0);
                            gifs.show(ui, GeoGifId::TvCast, 1.4, is_casting || is_playing);
                            ui.add_space(8.0);
                            gifs.show(ui, GeoGifId::Badge88x31, 1.5, true);

                            for (_, custom) in gifs.custom_gifs.iter_mut() {
                                ui.add_space(8.0);
                                let (tid, [cw, ch]) = custom.current_texture(true);
                                let scale = (56.0 / ch.max(1.0)).min(2.0);
                                ui.image(egui::load::SizedTexture::new(
                                    tid,
                                    Vec2::new(cw * scale, ch * scale),
                                ));
                            }
                        }
                    });
                });
            }

            // 3: Warm 1995 Living Room Radiotochka Wall & Pixel Fireplace + Dual Analog VU
            _ => {
                // Cozy wood grain + warm ambient hearth glow
                let glow_alpha = (35.0 + bass * 85.0 + ((time_sec * 6.0).sin() as f32).abs() * 20.0).min(160.0) as u8;
                painter.circle_filled(
                    Pos2::new(inner.center().x, inner.bottom() - 10.0),
                    (inner.width() * 0.32).max(90.0),
                    Color32::from_rgba_unmultiplied(255, 110, 20, glow_alpha),
                );
                // Pixel flames along bottom center
                let fire_w = (inner.width() * 0.45).min(360.0);
                let fire_left = inner.center().x - fire_w * 0.5;
                let cols = 28;
                let cw = fire_w / cols as f32;
                for c in 0..cols {
                    let flicker = ((time_sec * 9.0 + c as f64 * 1.7).sin().abs()
                        * 0.55
                        + (time_sec * 5.0 - c as f64 * 0.9).cos().abs() * 0.45) as f32;
                    let fh = (18.0 + flicker * 38.0 + bass * 26.0).min(inner.height() * 0.55);
                    let x = fire_left + c as f32 * cw;
                    painter.rect_filled(Rect::from_min_size(Pos2::new(x, inner.bottom() - fh), Vec2::new(cw - 1.5, fh)), 0.0, Color32::from_rgb(235, 80, 15));
                    painter.rect_filled(Rect::from_min_size(Pos2::new(x, inner.bottom() - fh * 0.65), Vec2::new(cw - 1.5, fh * 0.65)), 0.0, Color32::from_rgb(255, 185, 35));
                    painter.rect_filled(Rect::from_min_size(Pos2::new(x, inner.bottom() - fh * 0.30), Vec2::new(cw - 1.5, fh * 0.30)), 0.0, Color32::from_rgb(255, 245, 180));
                }

                // Dual Big Analog VU Meters + Retro Digital Desk Clock
                ui.scope_builder(egui::UiBuilder::new().max_rect(inner.shrink(6.0)), |ui| {
                    ui.horizontal(|ui| {
                        draw_analog_vu(ui, vu_l, vu_r, pal, Vec2::new(260.0, 62.0));
                        ui.add_space(14.0);
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(Local::now().format("%H:%M:%S").to_string())
                                    .monospace()
                                    .strong()
                                    .size(26.0)
                                    .color(Color32::from_rgb(255, 195, 90)),
                            );
                            ui.label(
                                egui::RichText::new(format!("📻 {}", station_name))
                                    .strong()
                                    .size(13.0)
                                    .color(Color32::from_rgb(245, 225, 190)),
                            );
                            if !track_title.is_empty() {
                                ui.label(
                                    egui::RichText::new(format!("♪ {}", track_title))
                                        .size(11.5)
                                        .color(Color32::from_rgb(255, 225, 145)),
                                );
                            }
                        });
                    });
                });
            }
        }
    }

    fn ui_history_window(&mut self, ctx: &egui::Context, pal: Palette) {
        if !self.show_history_window {
            return;
        }
        let lang = self.settings.lang;
        let mut open = self.show_history_window;
        egui::Window::new(tr(
            lang,
            "📜 Останні пісні та ефіри",
            "📜 Последние песни и эфиры",
        ))
        .open(&mut open)
        .default_size([520.0, 340.0])
        .resizable(true)
        .show(ctx, |ui| {
            let hist = self.metadata.history.lock().unwrap().clone();
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{} ({}):",
                        tr(lang, "Останні пісні та ефіри", "Последние песни и эфиры"),
                        hist.len()
                    ))
                    .strong()
                    .size(12.0),
                );
                if retro_button(
                    ui,
                    tr(lang, "🗑 Очистити", "🗑 Очистить"),
                    pal,
                    false,
                    Vec2::new(88.0, 20.0),
                )
                .clicked()
                {
                    self.metadata.clear_history();
                }
            });
            ui.add_space(4.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                if hist.is_empty() {
                    ui.label(tr(
                        lang,
                        "Історія з'явиться автоматично, коли надійдуть назви треків (наприклад на Радіоточці або Радіо Промінь).",
                        "История появится автоматически, когда поступят названия треков (например, на Радіоточці или Радіо Промінь).",
                    ));
                    return;
                }
                for entry in &hist {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("[{}]", entry.timestamp))
                                .monospace()
                                .size(11.0)
                                .color(pal.muted_text),
                        );
                        ui.label(
                            egui::RichText::new(format!("[{}]", entry.station_name))
                                .size(11.0)
                                .color(pal.accent),
                        );
                        ui.label(egui::RichText::new(&entry.title).size(12.0).strong());
                        if ui.small_button(tr(lang, "Копіювати", "Копировать")).clicked() {
                            ctx.copy_text(entry.title.clone());
                            self.set_toast(format!(
                                "{}: {}",
                                tr(lang, "Скопійовано", "Скопировано"),
                                entry.title
                            ));
                        }
                    });
                }
            });
        });
        self.show_history_window = open;
    }

    fn ui_chromecast_tab(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let cast_status = self.chromecast.status.lock().unwrap().clone();
        let devices = self.chromecast.devices.lock().unwrap().clone();

        ui.horizontal_wrapped(|ui| {
            let scanning = matches!(cast_status, CastStatus::Scanning);
            if retro_button(
                ui,
                if scanning { "⏳ Пошук..." } else { "🔍 Знайти Chromecast / ТБ" },
                pal,
                scanning,
                Vec2::new(178.0, 24.0),
            )
            .clicked()
            {
                self.chromecast.scan_lan();
            }

            if matches!(cast_status, CastStatus::Casting { .. } | CastStatus::Connecting(_)) {
                if retro_button(ui, "■ Зупинити трансляцію", pal, true, Vec2::new(154.0, 24.0))
                    .clicked()
                {
                    self.chromecast.stop_casting();
                }
            }

            ui.label("Статус:");
            let st_txt = match &cast_status {
                CastStatus::Disconnected => "Відключено".to_string(),
                CastStatus::Scanning => "Сканування мережі (_googlecast._tcp)...".to_string(),
                CastStatus::Connecting(name) => format!("Підключення до {name}..."),
                CastStatus::Casting {
                    device_name,
                    station_name,
                } => format!("📺 Трансляція на {device_name} ({station_name})"),
                CastStatus::Error(e) => format!("Помилка: {e}"),
            };
            ui.label(egui::RichText::new(st_txt).strong().color(pal.accent));
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Ручний IP (якщо ТБ в іншій підмережі):");
            ui.add(egui::TextEdit::singleline(&mut self.settings.manual_cast_ip).desired_width(130.0));
            if retro_button(ui, "▶ Транслювати на IP", pal, false, Vec2::new(142.0, 22.0)).clicked()
                && !self.settings.manual_cast_ip.trim().is_empty()
            {
                let dev = CastDevice {
                    name: format!("TV ({})", self.settings.manual_cast_ip.trim()),
                    model: "Chromecast".into(),
                    ip: self.settings.manual_cast_ip.trim().to_string(),
                    port: 8009,
                };
                self.cast_to_device(dev);
                self.save_settings();
            }

            ui.separator();
            let mut tv_vol = *self.chromecast.tv_volume.lock().unwrap();
            ui.label("Гучність ТБ:");
            if ui.add(egui::Slider::new(&mut tv_vol, 0.0..=1.0).show_value(false)).changed() {
                self.chromecast.set_tv_volume(tv_vol);
            }
        });

        ui.add_space(4.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            if devices.is_empty() {
                ui.label("Пристрої ще не знайдені. Натисніть «Знайти Chromecast / ТБ» (ПК і приставка/ТБ мають бути в одній Wi-Fi/LAN мережі).");
            }
            for dev in devices {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("📺 {} ({}) — {}:{}", dev.name, dev.model, dev.ip, dev.port))
                            .strong(),
                    );
                    if retro_button(ui, "▶ Надіслати ефір", pal, false, Vec2::new(124.0, 22.0))
                        .clicked()
                    {
                        self.cast_to_device(dev);
                    }
                });
            }
        });
    }

    fn cast_to_device(&self, dev: CastDevice) {
        let st = self.current_station();
        let cur = self.metadata.current.lock().unwrap().clone();
        let title = if !cur.stream_title.is_empty() {
            cur.stream_title
        } else if !cur.program_title.is_empty() {
            cur.program_title
        } else {
            st.tagline.to_string()
        };
        let cover = cur
            .cover_url
            .unwrap_or_else(|| st.fallback_cover_url.to_string());
        self.chromecast.cast_stream(
            dev,
            st.stream_urls[0].to_string(),
            st.full_name.to_string(),
            title,
            cover,
        );
    }

    fn ui_recordings_tab(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let (out_dir, items) = {
            let rec = self.recorder.lock().unwrap();
            (rec.output_dir.clone(), rec.list_recordings())
        };

        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(format!("Папка записів: {}", out_dir.display())).size(11.5),
            );
            if retro_button(ui, "📂 Відкрити папку", pal, false, Vec2::new(126.0, 22.0)).clicked()
            {
                self.recorder.lock().unwrap().open_folder();
            }
            if retro_button(ui, "🎨 Папка своїх GIF", pal, false, Vec2::new(126.0, 22.0)).clicked()
            {
                let _ = std::fs::create_dir_all(&self.gifs_dir);
                let _ = open::that(&self.gifs_dir);
            }
        });

        ui.add_space(4.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            if items.is_empty() {
                ui.label("Ще немає записаних пісень. Натисніть «● ЗАПИСАТИ ПІСНЮ» або «⏭ ЗАПИСАТИ НАСТУПНУ»!");
                return;
            }
            for item in items {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "[{}] {} ({:.1} КБ)",
                            item.modified_str,
                            item.file_name,
                            item.size_bytes as f64 / 1024.0
                        ))
                        .size(11.5),
                    );
                    if retro_button(ui, "▶ Слухати", pal, false, Vec2::new(76.0, 20.0)).clicked() {
                        Recorder::open_file(&item.path);
                    }
                });
            }
        });
    }

    fn ui_schedule_tab(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let lang = self.settings.lang;
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(tr(lang, "⏱ Таймер сну:", "⏱ Таймер сна:")).strong());
            for mins in [15u64, 30, 60] {
                if retro_button(ui, &format!("{mins} хв"), pal, false, Vec2::new(54.0, 22.0))
                    .clicked()
                {
                    self.sleep_until = Some(Instant::now() + Duration::from_secs(mins * 60));
                    self.set_toast(format!("Радіо-точка вимкнеться через {mins} хв"));
                }
            }
            if let Some(until) = self.sleep_until {
                let left = until.saturating_duration_since(Instant::now()).as_secs();
                ui.label(format!("Залишилось {:02}:{:02}", left / 60, left % 60));
                if retro_button(ui, tr(lang, "Скас.", "Отм."), pal, false, Vec2::new(48.0, 22.0)).clicked() {
                    self.sleep_until = None;
                }
            }

            ui.separator();
            if ui
                .checkbox(&mut self.settings.alarm_enabled, tr(lang, "⏰ Будильник:", "⏰ Будильник:"))
                .changed()
            {
                self.save_settings();
            }
            if ui
                .add(egui::DragValue::new(&mut self.settings.alarm_hour).range(0..=23).suffix(":"))
                .changed()
            {
                self.save_settings();
            }
            if ui
                .add(egui::DragValue::new(&mut self.settings.alarm_minute).range(0..=59))
                .changed()
            {
                self.save_settings();
            }
        });

        ui.add_space(4.0);
        let station = self.current_station();
        let (sched, loaded, err_msg, live_title, stream_title) = {
            let cur = self.metadata.current.lock().unwrap();
            (
                cur.schedule.clone(),
                cur.schedule_loaded,
                cur.schedule_error.clone(),
                cur.program_title.clone(),
                cur.stream_title.clone(),
            )
        };

        ui.horizontal_wrapped(|ui| {
            if retro_button(
                ui,
                tr(lang, "🔄 Оновити розклад", "🔄 Обновить расписание"),
                pal,
                false,
                Vec2::new(138.0, 22.0),
            )
            .clicked()
            {
                self.metadata.refresh_station_metadata(
                    station.id.to_string(),
                    station.metadata_source,
                    station.full_name.to_string(),
                    station.short_name.to_string(),
                    station.fallback_cover_url.to_string(),
                    Some(Arc::clone(&self.recorder)),
                );
            }
            ui.checkbox(
                &mut self.schedule_only_upcoming,
                tr(lang, "Починати з поточного ефіру", "Начинать с текущего эфира"),
            );
            if !live_title.is_empty() {
                ui.label(
                    egui::RichText::new(format!("🔴 {}: {}", tr(lang, "ЗАРАЗ", "СЕЙЧАС"), live_title))
                        .strong()
                        .color(pal.accent),
                );
            }
        });

        ui.add_space(4.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            if !loaded {
                ui.label(tr(
                    lang,
                    "⏳ Завантаження розкладу передач із ukr.radio / TAVR Media...",
                    "⏳ Загрузка расписания передач с ukr.radio / TAVR Media...",
                ));
                return;
            }
            if let Some(err) = err_msg {
                ui.label(egui::RichText::new(format!("⚠ {err}")).color(Color32::from_rgb(200, 40, 40)));
                return;
            }
            if sched.is_empty() {
                let info = if matches!(station.metadata_source, crate::stations::MetadataSource::IcyOnly) {
                    tr(
                        lang,
                        "ℹ Ця інтернет-станція веде безперервний музично-інформаційний потік без окремої сітки передач. Повний розклад доступний на каналах Суспільного (Радіоточка, Українське Радіо, Промінь, Культура, Тиса-ФМ, RUI).",
                        "ℹ Эта интернет-станция ведёт непрерывный эфир без отдельной сетки передач. Полное расписание доступно на каналах Суспільного.",
                    )
                } else {
                    tr(
                        lang,
                        "ℹ Сьогоднішня сітка передач для цієї станції порожня — натисніть «🔄 Оновити розклад».",
                        "ℹ Сегодняшняя сетка передач для этой станции пуста — нажмите «🔄 Обновить расписание».",
                    )
                };
                ui.label(info);
                if !stream_title.is_empty() {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(format!("▶ {}: {}", tr(lang, "Зараз в ефірі", "Сейчас в эфире"), stream_title)).strong());
                }
                return;
            }

            let start_idx = if self.schedule_only_upcoming {
                if let Some(on_idx) = sched.iter().position(|x| x.is_on_air) {
                    on_idx.saturating_sub(2)
                } else {
                    let now_hm = Local::now().format("%H:%M").to_string();
                    sched
                        .iter()
                        .position(|x| x.time.as_str() >= now_hm.as_str())
                        .unwrap_or(0)
                        .saturating_sub(2)
                }
            } else {
                0
            };

            for item in &sched[start_idx..] {
                ui.horizontal(|ui| {
                    if item.is_on_air {
                        ui.label(
                            egui::RichText::new("🔴 ЗАРАЗ")
                                .monospace()
                                .strong()
                                .color(Color32::from_rgb(220, 30, 30)),
                        );
                    }
                    ui.label(
                        egui::RichText::new(&item.time)
                            .monospace()
                            .strong()
                            .color(pal.accent),
                    );
                    let title_rt = if item.is_on_air {
                        egui::RichText::new(&item.title).strong()
                    } else {
                        egui::RichText::new(&item.title)
                    };
                    ui.label(title_rt);
                });
            }
        });
    }

    fn ui_feature_phone_tab(&mut self, ui: &mut egui::Ui, pal: Palette, time_sec: f64) {
        let lang = self.settings.lang;
        let items = self.recorder.lock().unwrap().list_recordings();
        if self.selected_rec_idx >= items.len() && !items.is_empty() {
            self.selected_rec_idx = 0;
        }
        let ringing = self
            .phone_ring_until
            .map(|t| Instant::now() < t)
            .unwrap_or(false);

        let lcd_label = if let Some(p) = &self.last_realtone_path {
            p.file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("RINGTONE")
                .chars()
                .take(14)
                .collect::<String>()
        } else {
            tr(lang, "Оберіть пісню", "Выбери песню").to_string()
        };

        ui.horizontal(|ui| {
            // Left: Animated Nokia 3310-style pixel phone!
            ui.vertical(|ui| {
                draw_pixel_phone_animation(ui, pal, time_sec, ringing, &lcd_label);
                ui.add_space(4.0);
                if retro_button(
                    ui,
                    tr(lang, "🔔 Дзинь! (анімація)", "🔔 Дзынь! (анимация)"),
                    pal,
                    ringing,
                    Vec2::new(150.0, 22.0),
                )
                .clicked()
                {
                    self.phone_ring_until = Some(Instant::now() + Duration::from_secs(4));
                }
            });

            ui.add_space(10.0);

            // Right: Clean Song Capture + Realtone Slicer + Phone Transfer
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(tr(
                        lang,
                        "📱 Зробити ріалтон або скачати цілу пісню на кнопковий телефон:",
                        "📱 Сделать реалтон или скачать целую песню на кнопочный телефон:",
                    ))
                    .strong()
                    .size(12.5),
                );
                ui.add_space(4.0);

                // Quick clean capture buttons so songs aren't chopped mid-track
                let (is_rec, is_armed) = {
                    let r = self.recorder.lock().unwrap();
                    (r.is_recording(), r.is_armed())
                };
                ui.horizontal_wrapped(|ui| {
                    if retro_button(
                        ui,
                        tr(lang, "● Скачати цю пісню", "● Скачать эту песню"),
                        pal,
                        is_rec,
                        Vec2::new(146.0, 24.0),
                    )
                    .clicked()
                    {
                        self.toggle_record_now();
                    }
                    if retro_button(
                        ui,
                        tr(
                            lang,
                            "⏭ Скачати наступну (цілком)",
                            "⏭ Скачать следующую (целиком)",
                        ),
                        pal,
                        is_armed,
                        Vec2::new(196.0, 24.0),
                    )
                    .clicked()
                    {
                        self.settings.stop_after_next_song = true;
                        self.toggle_arm_next_song();
                    }
                });

                ui.add_space(6.0);
                if items.is_empty() {
                    ui.label(tr(
                        lang,
                        "Записів ще немає. Натисніть «Скачати цю пісню» або «Скачати наступну (цілком)» — і потім виріжте ріалтон!",
                        "Записей пока нет. Нажмите «Скачать эту песню» или «Скачать следующую (целиком)» — и потом вырежьте реалтон!",
                    ));
                    return;
                }

                // Song selector
                ui.horizontal(|ui| {
                    ui.label(tr(lang, "Пісня:", "Песня:"));
                    let sel_name = items
                        .get(self.selected_rec_idx)
                        .map(|x| x.file_name.clone())
                        .unwrap_or_default();
                    egui::ComboBox::from_id_salt("phone_rec_combo")
                        .selected_text(sel_name)
                        .width(340.0)
                        .show_ui(ui, |ui| {
                            for (i, item) in items.iter().enumerate() {
                                ui.selectable_value(&mut self.selected_rec_idx, i, &item.file_name);
                            }
                        });
                });

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr(lang, "Старт (сек):", "Старт (сек):"));
                    ui.add(egui::DragValue::new(&mut self.realtone_start_sec).range(0.0..=600.0).speed(1.0));
                    ui.label(tr(lang, "Довжина (сек):", "Длина (сек):"));
                    ui.add(egui::DragValue::new(&mut self.realtone_dur_sec).range(5.0..=60.0).speed(1.0));
                    ui.checkbox(
                        &mut self.realtone_lofi_boost,
                        tr(lang, "🔊 Підсилення під динамік мобіли", "🔊 Усиление под динамик"),
                    );
                });

                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    let selected_path = items.get(self.selected_rec_idx).map(|x| x.path.clone());
                    if retro_button(
                        ui,
                        tr(lang, "🎵 Зробити ріалтон MP3", "🎵 Сделать реалтон MP3"),
                        pal,
                        false,
                        Vec2::new(158.0, 26.0),
                    )
                    .clicked()
                    {
                        if let Some(src) = &selected_path {
                            match make_mp3_realtone(
                                src,
                                &self.realtones_dir,
                                self.realtone_start_sec,
                                self.realtone_dur_sec,
                            ) {
                                Ok((dst, sz)) => {
                                    self.last_realtone_path = Some(dst);
                                    self.phone_ring_until =
                                        Some(Instant::now() + Duration::from_secs(4));
                                    self.set_toast(format!(
                                        "{} ({:.1} КБ)",
                                        tr(lang, "Ріалтон MP3 готовий!", "Реалтон MP3 готов!"),
                                        sz as f64 / 1024.0
                                    ));
                                }
                                Err(e) => self.set_toast(e),
                            }
                        }
                    }

                    if retro_button(
                        ui,
                        tr(lang, "📞 Зробити ріалтон WAV 16kHz", "📞 Сделать реалтон WAV 16kHz"),
                        pal,
                        false,
                        Vec2::new(178.0, 26.0),
                    )
                    .clicked()
                    {
                        if let Some(src) = &selected_path {
                            match make_wav_realtone(
                                src,
                                &self.realtones_dir,
                                self.realtone_start_sec,
                                self.realtone_dur_sec,
                                self.realtone_lofi_boost,
                            ) {
                                Ok((dst, sz)) => {
                                    self.last_realtone_path = Some(dst);
                                    self.phone_ring_until =
                                        Some(Instant::now() + Duration::from_secs(4));
                                    self.set_toast(format!(
                                        "{} ({:.1} КБ)",
                                        tr(lang, "Ріалтон WAV готовий!", "Реалтон WAV готов!"),
                                        sz as f64 / 1024.0
                                    ));
                                }
                                Err(e) => self.set_toast(e),
                            }
                        }
                    }
                });

                ui.add_space(6.0);
                // Transfer to phone: Bluetooth / SD card / Folder
                ui.horizontal_wrapped(|ui| {
                    let active_file = self
                        .last_realtone_path
                        .clone()
                        .or_else(|| items.get(self.selected_rec_idx).map(|x| x.path.clone()));

                    if retro_button(
                        ui,
                        tr(lang, "📡 Надіслати по Bluetooth", "📡 Отправить по Bluetooth"),
                        pal,
                        false,
                        Vec2::new(172.0, 24.0),
                    )
                    .clicked()
                    {
                        launch_windows_bluetooth_wizard(active_file.as_deref());
                        self.phone_ring_until = Some(Instant::now() + Duration::from_secs(4));
                    }

                    if retro_button(
                        ui,
                        tr(lang, "📂 Папка ріалтонів", "📂 Папка реалтонов"),
                        pal,
                        false,
                        Vec2::new(136.0, 24.0),
                    )
                    .clicked()
                    {
                        let _ = std::fs::create_dir_all(&self.realtones_dir);
                        let _ = open::that(&self.realtones_dir);
                    }

                    if retro_button(ui, "🔄 SD/USB", pal, false, Vec2::new(78.0, 24.0)).clicked() {
                        self.phone_drives = detect_phone_storage_roots();
                    }
                });

                if !self.phone_drives.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tr(lang, "Перекинути на диск/карту:", "Скинуть на диск/карту:"));
                        let active_file = self
                            .last_realtone_path
                            .clone()
                            .or_else(|| items.get(self.selected_rec_idx).map(|x| x.path.clone()));
                        for drv in self.phone_drives.clone() {
                            let lbl = format!("📤 {}", drv.display());
                            if retro_button(ui, &lbl, pal, false, Vec2::new(112.0, 22.0)).clicked()
                            {
                                if let Some(src) = &active_file {
                                    match copy_to_target_folder(src, &drv) {
                                        Ok(dst) => {
                                            self.phone_ring_until =
                                                Some(Instant::now() + Duration::from_secs(4));
                                            self.set_toast(format!(
                                                "{} {}",
                                                tr(lang, "Скопійовано у", "Скопировано в"),
                                                dst.display()
                                            ));
                                        }
                                        Err(e) => self.set_toast(e),
                                    }
                                }
                            }
                        }
                    });
                }
            });
        });
    }

    fn ui_settings_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: Palette) {
        let lang = self.settings.lang;

        // Clean Win95 Sub-Tabs inside Settings!
        ui.horizontal_wrapped(|ui| {
            for (sub, lbl) in [
                (
                    SettingsSubTab::Equalizer,
                    tr(lang, "🎛 Еквалайзер і Звук", "🎛 Эквалайзер и Звук"),
                ),
                (
                    SettingsSubTab::Appearance,
                    tr(lang, "🎨 Вигляд, Екран і Свято", "🎨 Оформление, Экран и Праздник"),
                ),
                (
                    SettingsSubTab::RadioAndFiles,
                    tr(lang, "🎙 Запис, Станції і GIF", "🎙 Запись, Станции и GIF"),
                ),
                (
                    SettingsSubTab::Updates,
                    tr(lang, "🔄 Оновлення і Про програму", "🔄 Обновление и О программе"),
                ),
            ] {
                let active = self.settings_tab == sub;
                if retro_button(ui, lbl, pal, active, Vec2::new(150.0, 22.0)).clicked() {
                    self.settings_tab = sub;
                }
            }
        });
        ui.add_space(6.0);

        egui::ScrollArea::vertical().show(ui, |ui| match self.settings_tab {
            SettingsSubTab::Equalizer => {
                ui.group(|ui| {
                    let mut eq_changed = false;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(tr(
                                lang,
                                "🎛 Еквалайзер (5 смуг) та Аудіо-процесор",
                                "🎛 Эквалайзер (5 полос) и Аудио-процессор",
                            ))
                            .strong(),
                        );
                        if ui
                            .checkbox(
                                &mut self.settings.eq.enabled,
                                tr(lang, "Увімкнути EQ", "Включить EQ"),
                            )
                            .changed()
                        {
                            eq_changed = true;
                        }
                        if ui
                            .checkbox(
                                &mut self.settings.eq.bass_boost,
                                tr(lang, "🔊 Бас-буст (+Sub)", "🔊 Бас-буст (+Sub)"),
                            )
                            .changed()
                        {
                            eq_changed = true;
                        }
                        if ui
                            .checkbox(
                                &mut self.settings.eq.soft_limiter,
                                tr(lang, "🛡 Лімітер", "🛡 Лимитер"),
                            )
                            .changed()
                        {
                            eq_changed = true;
                        }
                        if ui
                            .checkbox(
                                &mut self.settings.analog_dsp,
                                tr(lang, "📻 DSP «Радіо-точка»", "📻 DSP «Радио-точка»"),
                            )
                            .changed()
                        {
                            self.engine
                                .radio_tochka_dsp
                                .store(self.settings.analog_dsp, std::sync::atomic::Ordering::Relaxed);
                            self.save_settings();
                        }
                    });

                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tr(lang, "Пресети:", "Пресеты:"));
                        let presets: &[(&str, [f32; 5], f32)] = &[
                            (tr(lang, "Рівно (Flat)", "Ровно (Flat)"), [0.0, 0.0, 0.0, 0.0, 0.0], 0.0),
                            (tr(lang, "Радіо-точка", "Радио-точка"), [-7.0, 2.0, 5.5, 1.5, -8.0], 1.0),
                            (tr(lang, "Бас-буст", "Бас-буст"), [7.5, 4.0, 0.0, 1.0, 2.0], -1.0),
                            (tr(lang, "Рок / Хіт", "Рок / Хит"), [5.0, 1.5, -1.5, 3.5, 5.5], 0.0),
                            (tr(lang, "Диско 90-х", "Диско 90-х"), [6.0, 2.5, -2.0, 4.0, 6.0], -0.5),
                            (tr(lang, "Нічний теплий", "Ночной тёплый"), [4.0, 2.5, 0.5, -2.5, -4.5], 0.0),
                            (tr(lang, "Голос / Новини", "Голос / Новости"), [-4.0, 0.5, 4.5, 3.5, -1.5], 1.5),
                        ];
                        for &(name, vals, pre) in presets {
                            let is_cur = self.settings.eq.enabled
                                && self.settings.eq.bands.iter().zip(vals.iter()).all(|(a, b)| (a - b).abs() < 0.2);
                            if retro_button(ui, name, pal, is_cur, Vec2::new(88.0, 20.0)).clicked() {
                                self.settings.eq.enabled = true;
                                self.settings.eq.bands = vals;
                                self.settings.eq.preamp_db = pre;
                                eq_changed = true;
                            }
                        }
                    });

                    ui.add_space(6.0);
                    ui.columns(2, |cols| {
                        cols[0].vertical(|ui| {
                            for (idx, freq) in EQ_BAND_FREQS.iter().enumerate() {
                                let label = if *freq >= 1000.0 {
                                    format!("{:.1}kHz", freq / 1000.0)
                                } else {
                                    format!("{:.0} Hz", freq)
                                };
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(format!("{label:>7}")).monospace().size(11.0));
                                    if ui
                                        .add(
                                            egui::Slider::new(&mut self.settings.eq.bands[idx], -12.0..=12.0)
                                                .suffix(" dB")
                                                .fixed_decimals(1),
                                        )
                                        .changed()
                                    {
                                        self.settings.eq.enabled = true;
                                        eq_changed = true;
                                    }
                                });
                            }
                        });

                        cols[1].vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(tr(lang, "Preamp:", "Преамп:")).size(11.5));
                                if ui
                                    .add(
                                        egui::Slider::new(&mut self.settings.eq.preamp_db, -6.0..=12.0)
                                            .suffix(" dB")
                                            .fixed_decimals(1),
                                    )
                                    .changed()
                                {
                                    eq_changed = true;
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(tr(lang, "Стерео:", "Стерео:")).size(11.5));
                                if ui
                                    .add(
                                        egui::Slider::new(&mut self.settings.eq.stereo_width, 0.0..=1.8)
                                            .fixed_decimals(2),
                                    )
                                    .changed()
                                {
                                    eq_changed = true;
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(tr(lang, "Баланс:", "Баланс:")).size(11.5));
                                if ui
                                    .add(
                                        egui::Slider::new(&mut self.settings.eq.balance, -1.0..=1.0)
                                            .fixed_decimals(2),
                                    )
                                    .changed()
                                {
                                    eq_changed = true;
                                }
                            });
                            ui.add_space(6.0);
                            if retro_button(
                                ui,
                                tr(lang, "↺ Скинути весь звук", "↺ Сбросить весь звук"),
                                pal,
                                false,
                                Vec2::new(150.0, 22.0),
                            )
                            .clicked()
                            {
                                self.settings.eq = EqParams::default();
                                eq_changed = true;
                            }
                        });
                    });

                    if eq_changed {
                        self.engine.set_eq_params(self.settings.eq.clone());
                        self.save_settings();
                    }
                });
            }

            SettingsSubTab::Appearance => {
                ui.columns(2, |cols| {
                    cols[0].group(|ui| {
                        ui.label(egui::RichText::new(tr(lang, "🎨 Скін та Екран", "🎨 Скин и Экран")).strong());
                        for mode in [ThemeMode::RadioTochka95, ThemeMode::NewYear1998, ThemeMode::GeoCities1997] {
                            if ui.radio(self.settings.theme == mode, mode.label()).clicked() {
                                self.settings.theme = mode;
                                self.save_settings();
                            }
                        }
                        ui.add_space(4.0);
                        if ui
                            .checkbox(
                                &mut self.fullscreen,
                                tr(lang, "⛶ Повноекранний режим (F11)", "⛶ Полноэкранный режим (F11)"),
                            )
                            .changed()
                        {
                            if self.fullscreen {
                                self.compact_mode = false;
                            }
                            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
                        }
                        ui.horizontal(|ui| {
                            ui.label(tr(lang, "Мова:", "Язык:"));
                            if retro_button(ui, "🇺🇦 Українська", pal, lang == Lang::Uk, Vec2::new(104.0, 22.0))
                                .clicked()
                            {
                                self.settings.lang = Lang::Uk;
                                self.save_settings();
                            }
                            if retro_button(ui, "🇷🇺 Русский", pal, lang == Lang::Ru, Vec2::new(92.0, 22.0))
                                .clicked()
                            {
                                self.settings.lang = Lang::Ru;
                                self.settings.show_ru_independent = true;
                                self.save_settings();
                            }
                        });
                    });

                    cols[1].group(|ui| {
                        ui.label(egui::RichText::new(tr(lang, "🎄 Святкові ефекти та Історія", "🎄 Праздничные эффекты и История")).strong());
                        if ui
                            .checkbox(
                                &mut self.settings.garland_enabled,
                                tr(lang, "🎄 Новорічна гірлянда", "🎄 Новогодняя гирлянда"),
                            )
                            .changed()
                        {
                            self.save_settings();
                        }
                        if ui
                            .checkbox(
                                &mut self.settings.snow_enabled,
                                tr(lang, "❄ Піксельний сніг", "❄ Пиксельный снег"),
                            )
                            .changed()
                        {
                            self.save_settings();
                        }
                        if ui
                            .checkbox(
                                &mut self.settings.new_year_countdown,
                                tr(lang, "⏳ Відлік до Нового року", "⏳ Отсчёт до Нового года"),
                            )
                            .changed()
                        {
                            self.save_settings();
                        }
                        ui.add_space(4.0);
                        if retro_button(
                            ui,
                            tr(lang, "📜 Відкрити історію пісень", "📜 Открыть историю песен"),
                            pal,
                            self.show_history_window,
                            Vec2::new(172.0, 22.0),
                        )
                        .clicked()
                        {
                            self.show_history_window = !self.show_history_window;
                        }
                    });
                });
            }

            SettingsSubTab::RadioAndFiles => {
                ui.group(|ui| {
                    ui.label(egui::RichText::new(tr(lang, "🎙 Станції, Запис і Власні Відео-Гіфки", "🎙 Станции, Запись и Свои Видео-Гифки")).strong());
                    if ui
                        .checkbox(
                            &mut self.settings.show_ru_independent,
                            tr(lang, "🕊 Незалежні RU станції (RFI / Радіо Свобода)", "🕊 Независимые RU станции (RFI / Радио Свобода)"),
                        )
                        .changed()
                    {
                        self.save_settings();
                    }
                    if ui
                        .checkbox(
                            &mut self.settings.stop_after_next_song,
                            tr(lang, "⏹ Автостоп після запису наступної пісні", "⏹ Автостоп после записи следующей песни"),
                        )
                        .changed()
                    {
                        self.recorder
                            .lock()
                            .unwrap()
                            .set_stop_after_song(self.settings.stop_after_next_song);
                        self.save_settings();
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if retro_button(ui, tr(lang, "🎬 Папка Video-GIF", "🎬 Папка Video-GIF"), pal, false, Vec2::new(140.0, 24.0)).clicked() {
                            let _ = std::fs::create_dir_all(&self.gifs_dir);
                            let _ = open::that(&self.gifs_dir);
                        }
                        if retro_button(ui, tr(lang, "🔄 Перезавантажити GIF", "🔄 Перезагрузить GIF"), pal, false, Vec2::new(152.0, 24.0)).clicked() {
                            let count = if let Some(gifs) = &mut self.gifs {
                                gifs.reload_custom(ctx, &self.gifs_dir);
                                Some(gifs.custom_gifs.len())
                            } else {
                                None
                            };
                            if let Some(n) = count {
                                self.set_toast(format!("{}: {}", tr(lang, "Завантажено своїх GIF", "Загружено своих GIF"), n));
                            }
                        }
                        if retro_button(ui, tr(lang, "📁 Папка записів", "📁 Папка записей"), pal, false, Vec2::new(124.0, 24.0)).clicked() {
                            let dir = self.recorder.lock().unwrap().output_dir.clone();
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = open::that(&dir);
                        }
                        if retro_button(ui, tr(lang, "📱 Папка ріалтонів", "📱 Папка реалтонов"), pal, false, Vec2::new(136.0, 24.0)).clicked() {
                            let _ = std::fs::create_dir_all(&self.realtones_dir);
                            let _ = open::that(&self.realtones_dir);
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(tr(
                            lang,
                            "Підказка: кидайте будь-які .gif (відео-гіфки або ретро-анімації) у «Папку Video-GIF» — вони одразу з'являться у «Панелі крутості»!",
                            "Подсказка: кидайте любые .gif (видео-гифки или ретро-анимации) в «Папку Video-GIF» — они сразу появятся в «Панели крутости»!",
                        ))
                        .size(11.5)
                        .color(pal.muted_text),
                    );
                });
            }

            SettingsSubTab::Updates => {
                ui.horizontal_wrapped(|ui| {
                    if let Some(tex) = &self.logo_tex {
                        ui.image(egui::load::SizedTexture::new(tex.id(), Vec2::new(260.0, 65.0)));
                    }
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Радіо-Точка 95 v{} (Windows x64)",
                                env!("CARGO_PKG_VERSION")
                            ))
                            .strong()
                            .size(13.0),
                        );
                        ui.label(
                            egui::RichText::new(tr(
                                lang,
                                "Фанатський некомерційний ретро-плеєр (1995-2026)",
                                "Фанатский некоммерческий ретро-плеер (1995-2026)",
                            ))
                            .size(11.5),
                        );
                    });
                });

                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.label(
                        egui::RichText::new(tr(
                            lang,
                            "🔄 Оновлення прямо з програми:",
                            "🔄 Обновление прямо из программы:",
                        ))
                        .strong(),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Manifest URL:");
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut self.settings.update_manifest_url)
                                    .desired_width(340.0)
                                    .hint_text("https://radiotochka95.netlify.app/version.json"),
                            )
                            .changed()
                        {
                            self.save_settings();
                        }
                        if retro_button(
                            ui,
                            tr(lang, "🔍 Перевірити оновлення", "🔍 Проверить обновления"),
                            pal,
                            false,
                            Vec2::new(164.0, 24.0),
                        )
                        .clicked()
                        {
                            self.updater
                                .check_updates(self.settings.update_manifest_url.clone());
                        }
                    });

                    let up_st = self.updater.status.lock().unwrap().clone();
                    match up_st {
                        UpdateStatus::Idle => {}
                        UpdateStatus::Checking => {
                            ui.label(tr(lang, "⏳ Перевірка версії...", "⏳ Проверка версии..."));
                        }
                        UpdateStatus::UpToDate(v) => {
                            ui.label(
                                egui::RichText::new(format!(
                                    "✔ {} (v{v})",
                                    tr(lang, "У вас найновіша версія!", "У вас самая новая версия!")
                                ))
                                .color(pal.accent),
                            );
                        }
                        UpdateStatus::Available(m) => {
                            ui.horizontal_wrapped(|ui| {
                                let notes = if lang == Lang::Ru { &m.notes_ru } else { &m.notes_uk };
                                ui.label(format!(
                                    "★ {} v{}: {notes}",
                                    tr(lang, "Доступне оновлення", "Доступно обновление"),
                                    m.latest_version
                                ));
                                if retro_button(
                                    ui,
                                    tr(lang, "⬇ Завантажити та оновити", "⬇ Скачать и обновить"),
                                    pal,
                                    true,
                                    Vec2::new(178.0, 24.0),
                                )
                                .clicked()
                                {
                                    self.updater.download_and_install(m.download_url);
                                }
                            });
                        }
                        UpdateStatus::Downloading { percent, bytes } => {
                            ui.label(format!(
                                "⬇ {} {}% ({:.1} МБ)...",
                                tr(lang, "Завантаження оновлення:", "Загрузка обновления:"),
                                percent,
                                bytes as f64 / (1024.0 * 1024.0)
                            ));
                        }
                        UpdateStatus::ReadyToInstall(path) => {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(tr(
                                    lang,
                                    "✔ Інсталятор готовий! Натисніть для запуску:",
                                    "✔ Установщик готов! Нажмите для запуска:",
                                ));
                                if retro_button(
                                    ui,
                                    tr(lang, "⚡ Встановити зараз", "⚡ Установить сейчас"),
                                    pal,
                                    true,
                                    Vec2::new(150.0, 24.0),
                                )
                                .clicked()
                                {
                                    if AppUpdater::launch_installer(&path).is_ok() {
                                        self.engine.stop();
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                }
                            });
                        }
                        UpdateStatus::Error(e) => {
                            ui.label(egui::RichText::new(format!("❌ {e}")).color(Color32::from_rgb(200, 30, 30)));
                        }
                    }
                });
            }
        });
    }
}

fn scrolling_slice(text: &str, max_chars: usize, time_sec: f64) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text.to_string();
    }
    let gap = "   ***   ";
    let mut padded: Vec<char> = chars;
    padded.extend(gap.chars());
    let n = padded.len();
    let offset = ((time_sec * 4.5) as usize) % n;
    let mut out = String::with_capacity(max_chars);
    for i in 0..max_chars {
        out.push(padded[(offset + i) % n]);
    }
    out
}
