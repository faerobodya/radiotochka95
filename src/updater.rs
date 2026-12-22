use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct UpdateManifest {
    pub latest_version: String,
    pub download_url: String,
    pub notes_uk: String,
    pub notes_ru: String,
}

#[derive(Clone, Debug)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate(String),
    Available(UpdateManifest),
    Downloading { percent: u8, bytes: u64 },
    ReadyToInstall(PathBuf),
    Error(String),
}

pub struct AppUpdater {
    pub status: Arc<Mutex<UpdateStatus>>,
}

impl AppUpdater {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            status: Arc::new(Mutex::new(UpdateStatus::Idle)),
        })
    }

    pub fn check_updates(self: &Arc<Self>, manifest_url: String) {
        *self.status.lock().unwrap() = UpdateStatus::Checking;
        let status = Arc::clone(&self.status);

        thread::spawn(move || {
            let url = manifest_url.trim();
            if url.is_empty() {
                *status.lock().unwrap() =
                    UpdateStatus::Error("Вкажіть URL файлу оновлення (version.json)".into());
                return;
            }
            let client = reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(10))
                .user_agent("Radiotochka95-Updater/1.1")
                .build()
                .unwrap_or_else(|_| reqwest::blocking::Client::new());

            let resp = match client.get(url).send() {
                Ok(r) if r.status().is_success() => r,
                Ok(r) => {
                    *status.lock().unwrap() =
                        UpdateStatus::Error(format!("HTTP {}", r.status()));
                    return;
                }
                Err(e) => {
                    *status.lock().unwrap() = UpdateStatus::Error(format!("{e}"));
                    return;
                }
            };

            let manifest: UpdateManifest = match resp.json() {
                Ok(m) => m,
                Err(e) => {
                    *status.lock().unwrap() =
                        UpdateStatus::Error(format!("JSON помилка: {e}"));
                    return;
                }
            };

            let current = env!("CARGO_PKG_VERSION");
            if is_newer(&manifest.latest_version, current) {
                *status.lock().unwrap() = UpdateStatus::Available(manifest);
            } else {
                *status.lock().unwrap() = UpdateStatus::UpToDate(current.to_string());
            }
        });
    }

    pub fn download_and_install(self: &Arc<Self>, download_url: String) {
        *self.status.lock().unwrap() = UpdateStatus::Downloading {
            percent: 0,
            bytes: 0,
        };
        let status = Arc::clone(&self.status);

        thread::spawn(move || {
            let client = reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(120))
                .user_agent("Radiotochka95-Updater/1.1")
                .build()
                .unwrap_or_else(|_| reqwest::blocking::Client::new());

            let mut resp = match client.get(&download_url).send() {
                Ok(r) if r.status().is_success() => r,
                Ok(r) => {
                    *status.lock().unwrap() =
                        UpdateStatus::Error(format!("HTTP {}", r.status()));
                    return;
                }
                Err(e) => {
                    *status.lock().unwrap() = UpdateStatus::Error(format!("{e}"));
                    return;
                }
            };

            let total = resp.content_length().unwrap_or(0);
            let dst = std::env::temp_dir().join("Radiotochka95-Setup-Update.exe");
            let mut file = match std::fs::File::create(&dst) {
                Ok(f) => f,
                Err(e) => {
                    *status.lock().unwrap() = UpdateStatus::Error(format!("{e}"));
                    return;
                }
            };

            let mut buf = [0u8; 16384];
            let mut written = 0u64;
            let mut header = [0u8; 2];
            let mut got_header = false;

            loop {
                match resp.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if !got_header && n >= 2 {
                            header = [buf[0], buf[1]];
                            got_header = true;
                        }
                        if file.write_all(&buf[..n]).is_err() {
                            *status.lock().unwrap() =
                                UpdateStatus::Error("Помилка запису файлу".into());
                            return;
                        }
                        written += n as u64;
                        let pct = if total > 0 {
                            ((written * 100) / total).min(100) as u8
                        } else {
                            50
                        };
                        *status.lock().unwrap() = UpdateStatus::Downloading {
                            percent: pct,
                            bytes: written,
                        };
                    }
                    Err(e) => {
                        *status.lock().unwrap() = UpdateStatus::Error(format!("{e}"));
                        return;
                    }
                }
            }
            let _ = file.flush();

            if header != *b"MZ" || written < 100_000 {
                *status.lock().unwrap() =
                    UpdateStatus::Error("Завантажений файл не є інсталятором Windows".into());
                return;
            }

            *status.lock().unwrap() = UpdateStatus::ReadyToInstall(dst);
        });
    }

    pub fn launch_installer(path: &PathBuf) -> Result<(), String> {
        Command::new(path)
            .spawn()
            .map_err(|e| format!("Не вдалося запустити інсталятор: {e}"))?;
        Ok(())
    }
}

pub fn is_newer(remote: &str, local: &str) -> bool {
    let parse = |s: &str| -> Vec<u32> {
        s.trim()
            .trim_start_matches('v')
            .split('.')
            .filter_map(|p| p.parse::<u32>().ok())
            .collect()
    };
    let r = parse(remote);
    let l = parse(local);
    let max_len = r.len().max(l.len());
    for i in 0..max_len {
        let rv = *r.get(i).unwrap_or(&0);
        let lv = *l.get(i).unwrap_or(&0);
        if rv > lv {
            return true;
        }
        if rv < lv {
            return false;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_version_comparison_works() {
        assert!(is_newer("1.1.1", "1.1.0"));
        assert!(is_newer("1.2.0", "1.1.9"));
        assert!(!is_newer("1.1.1", "1.1.1"));
        assert!(!is_newer("1.1.0", "1.1.1"));
    }
}
