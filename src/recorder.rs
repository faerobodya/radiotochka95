use chrono::Local;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordingState {
    Idle,
    RecordingNow {
        file_path: PathBuf,
        title: String,
        bytes_written: u64,
        started_at: Instant,
    },
    ArmedForNext {
        armed_while_title: String,
        stop_after_song: bool,
    },
    RecordingNext {
        file_path: PathBuf,
        title: String,
        bytes_written: u64,
        started_at: Instant,
        stop_after_song: bool,
    },
}

#[derive(Clone, Debug)]
pub struct RecordedTrackInfo {
    pub path: PathBuf,
    pub file_name: String,
    pub size_bytes: u64,
    pub modified_str: String,
}

pub struct Recorder {
    pub output_dir: PathBuf,
    pub state: RecordingState,
    file: Option<File>,
    pub last_completed_message: Option<String>,
}

impl Recorder {
    pub fn new(output_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&output_dir);
        Self {
            output_dir,
            state: RecordingState::Idle,
            file: None,
            last_completed_message: None,
        }
    }

    pub fn is_recording(&self) -> bool {
        matches!(
            self.state,
            RecordingState::RecordingNow { .. } | RecordingState::RecordingNext { .. }
        )
    }

    pub fn is_armed(&self) -> bool {
        matches!(self.state, RecordingState::ArmedForNext { .. })
    }

    pub fn start_now(&mut self, station_name: &str, track_title: &str) -> Result<PathBuf, String> {
        self.stop_internal(false);
        let title = if track_title.trim().is_empty() {
            station_name.to_string()
        } else {
            track_title.trim().to_string()
        };
        let path = self.make_file_path(station_name, &title);
        let f = File::create(&path).map_err(|e| format!("Не вдалося створити файл: {e}"))?;
        self.file = Some(f);
        self.state = RecordingState::RecordingNow {
            file_path: path.clone(),
            title,
            bytes_written: 0,
            started_at: Instant::now(),
        };
        self.last_completed_message = None;
        Ok(path)
    }

    pub fn arm_next_song(&mut self, current_title: &str, stop_after_song: bool) {
        self.stop_internal(false);
        self.state = RecordingState::ArmedForNext {
            armed_while_title: current_title.trim().to_string(),
            stop_after_song,
        };
        self.last_completed_message = None;
    }

    pub fn set_stop_after_song(&mut self, stop_after: bool) {
        match &mut self.state {
            RecordingState::ArmedForNext {
                stop_after_song, ..
            } => *stop_after_song = stop_after,
            RecordingState::RecordingNext {
                stop_after_song, ..
            } => *stop_after_song = stop_after,
            _ => {}
        }
    }

    pub fn stop(&mut self) {
        self.stop_internal(true);
    }

    fn stop_internal(&mut self, set_msg: bool) {
        if let Some(mut f) = self.file.take() {
            let _ = f.flush();
        }
        if set_msg {
            match &self.state {
                RecordingState::RecordingNow {
                    file_path,
                    bytes_written,
                    ..
                }
                | RecordingState::RecordingNext {
                    file_path,
                    bytes_written,
                    ..
                } => {
                    let fname = file_path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("record.mp3");
                    self.last_completed_message = Some(format!(
                        "Збережено: {} ({:.1} КБ)",
                        fname,
                        *bytes_written as f64 / 1024.0
                    ));
                }
                _ => {}
            }
        }
        self.state = RecordingState::Idle;
    }

    pub fn on_track_changed(&mut self, station_name: &str, new_title: &str) {
        let clean_new = new_title.trim();
        if clean_new.is_empty() {
            return;
        }
        match self.state.clone() {
            RecordingState::ArmedForNext {
                armed_while_title,
                stop_after_song,
            } => {
                if !clean_new.eq_ignore_ascii_case(armed_while_title.trim()) {
                    let path = self.make_file_path(station_name, clean_new);
                    if let Ok(f) = File::create(&path) {
                        self.file = Some(f);
                        self.state = RecordingState::RecordingNext {
                            file_path: path,
                            title: clean_new.to_string(),
                            bytes_written: 0,
                            started_at: Instant::now(),
                            stop_after_song,
                        };
                    }
                }
            }
            RecordingState::RecordingNext {
                title,
                stop_after_song,
                ..
            } => {
                if stop_after_song && !clean_new.eq_ignore_ascii_case(title.trim()) {
                    self.stop_internal(true);
                }
            }
            _ => {}
        }
    }

    pub fn write_audio_chunk(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        if let Some(f) = &mut self.file {
            if f.write_all(bytes).is_ok() {
                match &mut self.state {
                    RecordingState::RecordingNow { bytes_written, .. }
                    | RecordingState::RecordingNext { bytes_written, .. } => {
                        *bytes_written += bytes.len() as u64;
                    }
                    _ => {}
                }
            }
        }
    }

    fn make_file_path(&self, station_name: &str, title: &str) -> PathBuf {
        let _ = fs::create_dir_all(&self.output_dir);
        let stamp = Local::now().format("%Y-%m-%d_%H-%M-%S");
        let safe_station = sanitize_filename(station_name, 24);
        let safe_title = sanitize_filename(title, 72);
        let filename = format!("{stamp}_{safe_station}_{safe_title}.mp3");
        self.output_dir.join(filename)
    }

    pub fn list_recordings(&self) -> Vec<RecordedTrackInfo> {
        let mut items = Vec::new();
        if let Ok(entries) = fs::read_dir(&self.output_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("mp3"))
                    .unwrap_or(false)
                {
                    if let Ok(meta) = entry.metadata() {
                        let modified_str = meta
                            .modified()
                            .ok()
                            .map(|t| {
                                let dt: chrono::DateTime<Local> = t.into();
                                dt.format("%d.%m %H:%M").to_string()
                            })
                            .unwrap_or_default();
                        items.push(RecordedTrackInfo {
                            file_name: p
                                .file_name()
                                .and_then(|s| s.to_str())
                                .unwrap_or("")
                                .to_string(),
                            path: p,
                            size_bytes: meta.len(),
                            modified_str,
                        });
                    }
                }
            }
        }
        items.sort_by(|a, b| b.file_name.cmp(&a.file_name));
        items
    }

    pub fn open_folder(&self) {
        let _ = fs::create_dir_all(&self.output_dir);
        let _ = open::that(&self.output_dir);
    }

    pub fn open_file(path: &Path) {
        let _ = open::that(path);
    }
}

fn sanitize_filename(input: &str, max_chars: usize) -> String {
    let bad = ['<', '>', ':', '"', '/', '\\', '|', '?', '*', '\r', '\n', '\t'];
    let mut out = String::new();
    for ch in input.chars() {
        if bad.contains(&ch) || ch.is_control() {
            out.push('_');
        } else {
            out.push(ch);
        }
        if out.chars().count() >= max_chars {
            break;
        }
    }
    let trimmed = out.trim().trim_matches('.').to_string();
    if trimmed.is_empty() {
        "track".to_string()
    } else {
        trimmed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arm_next_song_starts_on_track_change_and_autostops() {
        let dir = std::env::temp_dir().join("rt95_test_rec");
        let _ = fs::remove_dir_all(&dir);
        let mut rec = Recorder::new(dir.clone());

        rec.arm_next_song("Old Song", true);
        assert!(rec.is_armed());

        // Same song should NOT trigger recording
        rec.on_track_changed("РАДІОТОЧКА", "Old Song");
        assert!(rec.is_armed());
        assert!(!rec.is_recording());

        // New song triggers recording
        rec.on_track_changed("РАДІОТОЧКА", "Степан Галябарда - Візерунки шляхів");
        assert!(rec.is_recording());
        rec.write_audio_chunk(b"MP3DATA");

        // Following song stops recording when stop_after_song is true
        rec.on_track_changed("РАДІОТОЧКА", "Next Song");
        assert!(!rec.is_recording());
        assert_eq!(rec.list_recordings().len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
