use crate::recorder::Recorder;
use crate::stations::MetadataSource;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub timestamp: String,
    pub station_name: String,
    pub title: String,
    pub artist: String,
    pub track: String,
    pub cover_url: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ProgramScheduleItem {
    pub time: String,
    pub title: String,
    pub cover_url: Option<String>,
    pub is_on_air: bool,
}

#[derive(Clone, Debug, Default)]
pub struct NowPlayingInfo {
    pub station_id: String,
    pub station_name: String,
    pub stream_title: String,
    pub artist: String,
    pub track: String,
    pub program_title: String,
    pub program_time: String,
    pub cover_url: Option<String>,
    pub cover_rgba: Option<(u32, u32, Vec<u8>)>,
    pub cover_source_tag: String,
    pub schedule: Vec<ProgramScheduleItem>,
    pub schedule_loaded: bool,
    pub schedule_error: Option<String>,
}

pub struct MetadataService {
    pub current: Arc<Mutex<NowPlayingInfo>>,
    pub history: Arc<Mutex<Vec<HistoryEntry>>>,
    history_path: PathBuf,
    cover_cache: Arc<Mutex<HashMap<String, Option<String>>>>,
    image_cache: Arc<Mutex<HashMap<String, (u32, u32, Vec<u8>)>>>,
    client: reqwest::blocking::Client,
}

impl MetadataService {
    pub fn new(data_dir: PathBuf) -> Arc<Self> {
        let _ = fs::create_dir_all(&data_dir);
        let history_path = data_dir.join("history.json");
        let saved_history = fs::read_to_string(&history_path)
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<HistoryEntry>>(&s).ok())
            .unwrap_or_default();

        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(16))
            .user_agent("Radiotochka95/1.3 (Suspilne Retro Player)")
            .build()
            .unwrap_or_else(|_| reqwest::blocking::Client::new());

        Arc::new(Self {
            current: Arc::new(Mutex::new(NowPlayingInfo::default())),
            history: Arc::new(Mutex::new(saved_history)),
            history_path,
            cover_cache: Arc::new(Mutex::new(HashMap::new())),
            image_cache: Arc::new(Mutex::new(HashMap::new())),
            client,
        })
    }

    pub fn set_station(
        self: &Arc<Self>,
        station_id: &str,
        source: MetadataSource,
        station_name: &str,
        short_name: &str,
        fallback_cover: &str,
        recorder: Option<Arc<Mutex<Recorder>>>,
    ) {
        {
            let mut cur = self.current.lock().unwrap();
            cur.station_id = station_id.to_string();
            cur.station_name = station_name.to_string();
            cur.stream_title.clear();
            cur.artist.clear();
            cur.track.clear();
            cur.program_title.clear();
            cur.program_time.clear();
            cur.cover_url = Some(fallback_cover.to_string());
            cur.cover_rgba = None;
            cur.cover_source_tag = match source {
                MetadataSource::Suspilne(_) => "Суспільне Радіо".to_string(),
                MetadataSource::Tavr(_) => "TAVR Media".to_string(),
                MetadataSource::IcyOnly => "Онлайн-ефір".to_string(),
            };
            cur.schedule.clear();
            cur.schedule_loaded = false;
            cur.schedule_error = None;
        }
        self.refresh_station_metadata(
            station_id.to_string(),
            source,
            station_name.to_string(),
            short_name.to_string(),
            fallback_cover.to_string(),
            recorder,
        );
    }

    pub fn on_icy_title(self: &Arc<Self>, station_id: &str, station_name: &str, raw_title: &str, fallback_cover: &str) {
        let clean = raw_title.trim();
        if clean.is_empty() {
            return;
        }
        let (artist, track) = split_artist_track(clean);
        let already_same = {
            let mut cur = self.current.lock().unwrap();
            if cur.station_id != station_id {
                return;
            }
            if cur.stream_title == clean {
                true
            } else {
                cur.stream_title = clean.to_string();
                cur.artist = artist.clone();
                cur.track = track.clone();
                false
            }
        };

        if already_same {
            return;
        }

        // Push to history
        {
            let mut hist = self.history.lock().unwrap();
            let dup_top = hist
                .first()
                .map(|h| h.title == clean && h.station_name == station_name)
                .unwrap_or(false);
            if !dup_top {
                hist.insert(
                    0,
                    HistoryEntry {
                        timestamp: Local::now().format("%H:%M:%S").to_string(),
                        station_name: station_name.to_string(),
                        title: clean.to_string(),
                        artist: artist.clone(),
                        track: track.clone(),
                        cover_url: None,
                    },
                );
                hist.truncate(120);
                if let Ok(json) = serde_json::to_string_pretty(&*hist) {
                    let _ = fs::write(&self.history_path, json);
                }
            }
        }

        // Fetch cover art asynchronously
        let me = Arc::clone(self);
        let sid = station_id.to_string();
        let q_title = clean.to_string();
        let fb = fallback_cover.to_string();
        thread::spawn(move || {
            let found = me.lookup_cover_url(&artist, &track, &q_title);
            let chosen_url = found.clone().unwrap_or_else(|| {
                let cur = me.current.lock().unwrap();
                cur.cover_url.clone().unwrap_or(fb.clone())
            });
            let tag = if found.is_some() {
                "Обкладинка альбому".to_string()
            } else {
                "Обкладинка каналу".to_string()
            };
            let rgba = me.download_image_rgba(&chosen_url);
            let mut cur = me.current.lock().unwrap();
            if cur.station_id == sid && cur.stream_title == q_title {
                cur.cover_url = Some(chosen_url.clone());
                cur.cover_source_tag = tag;
                if rgba.is_some() {
                    cur.cover_rgba = rgba;
                }
            }
            // Update top history cover_url if available
            if let Some(url) = found {
                let mut hist = me.history.lock().unwrap();
                if let Some(first) = hist.first_mut() {
                    if first.title == q_title {
                        first.cover_url = Some(url);
                        if let Ok(json) = serde_json::to_string_pretty(&*hist) {
                            let _ = fs::write(&me.history_path, json);
                        }
                    }
                }
            }
        });
    }

    pub fn refresh_station_metadata(
        self: &Arc<Self>,
        station_id: String,
        source: MetadataSource,
        station_name: String,
        short_name: String,
        fallback_cover: String,
        recorder: Option<Arc<Mutex<Recorder>>>,
    ) {
        match source {
            MetadataSource::Suspilne(channel_id) => {
                self.refresh_station_page(station_id, channel_id, fallback_cover);
            }
            MetadataSource::Tavr(slug) => {
                self.refresh_tavr_station(
                    station_id,
                    slug,
                    station_name,
                    short_name,
                    fallback_cover,
                    recorder,
                );
            }
            MetadataSource::IcyOnly => {
                {
                    let mut cur = self.current.lock().unwrap();
                    if cur.station_id == station_id {
                        cur.schedule_loaded = true;
                        cur.schedule_error = None;
                    }
                }
                let me = Arc::clone(self);
                thread::spawn(move || {
                    let rgba = me.download_image_rgba(&fallback_cover);
                    let mut cur = me.current.lock().unwrap();
                    if cur.station_id == station_id && cur.cover_rgba.is_none() {
                        cur.cover_rgba = rgba;
                    }
                });
            }
        }
    }

    fn refresh_tavr_station(
        self: &Arc<Self>,
        station_id: String,
        slug: &'static str,
        station_name: String,
        short_name: String,
        fallback_cover: String,
        recorder: Option<Arc<Mutex<Recorder>>>,
    ) {
        let me = Arc::clone(self);
        thread::spawn(move || {
            let url = format!("https://o.tavr.media/{slug}");
            let Ok(resp) = me.client.get(&url).send() else {
                let rgba = me.download_image_rgba(&fallback_cover);
                let mut cur = me.current.lock().unwrap();
                if cur.station_id == station_id {
                    cur.schedule_loaded = true;
                    cur.schedule_error = Some("Не вдалося завантажити плейлист TAVR Media".to_string());
                    if cur.cover_rgba.is_none() {
                        cur.cover_rgba = rgba;
                    }
                }
                return;
            };
            let Ok(items) = resp.json::<Vec<serde_json::Value>>() else {
                return;
            };
            let Some(first) = items.first() else {
                return;
            };

            let singer = first["singer"].as_str().unwrap_or("").trim();
            let song = first["song"].as_str().unwrap_or("").trim();
            let title = if !singer.is_empty() && !song.is_empty() {
                format!("{singer} - {song}")
            } else if !song.is_empty() {
                song.to_string()
            } else {
                singer.to_string()
            };

            let cover_url = first["cover"]
                .as_str()
                .or_else(|| first["singer_img"].as_str())
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.to_string());

            let schedule: Vec<ProgramScheduleItem> = items
                .iter()
                .take(12)
                .filter_map(|it| {
                    let t = it["time"].as_str().unwrap_or("").to_string();
                    let a = it["singer"].as_str().unwrap_or("").trim();
                    let s = it["song"].as_str().unwrap_or("").trim();
                    let label = if !a.is_empty() && !s.is_empty() {
                        format!("{a} - {s}")
                    } else {
                        format!("{a}{s}")
                    };
                    if label.is_empty() {
                        None
                    } else {
                        Some(ProgramScheduleItem {
                            time: t,
                            title: label,
                            cover_url: it["cover"].as_str().map(|c| c.to_string()),
                            is_on_air: false,
                        })
                    }
                })
                .collect();

            {
                let mut cur = me.current.lock().unwrap();
                if cur.station_id == station_id {
                    if let Some(first) = cur.schedule.first_mut() {
                        // First item in TAVR feed is currently playing
                        first.is_on_air = true;
                    }
                    cur.schedule = schedule;
                    if let Some(first) = cur.schedule.first_mut() {
                        first.is_on_air = true;
                    }
                    cur.schedule_loaded = true;
                    cur.schedule_error = None;
                }
            }

            if title.is_empty() {
                return;
            }

            let changed = {
                let mut cur = me.current.lock().unwrap();
                if cur.station_id != station_id {
                    return;
                }
                if cur.stream_title == title {
                    false
                } else {
                    cur.stream_title = title.clone();
                    cur.artist = singer.to_string();
                    cur.track = song.to_string();
                    true
                }
            };

            if !changed {
                return;
            }

            if let Some(rec) = recorder {
                rec.lock().unwrap().on_track_changed(&short_name, &title);
            }

            {
                let mut hist = me.history.lock().unwrap();
                let dup_top = hist
                    .first()
                    .map(|h| h.title == title && h.station_name == station_name)
                    .unwrap_or(false);
                if !dup_top {
                    hist.insert(
                        0,
                        HistoryEntry {
                            timestamp: Local::now().format("%H:%M:%S").to_string(),
                            station_name: station_name.clone(),
                            title: title.clone(),
                            artist: singer.to_string(),
                            track: song.to_string(),
                            cover_url: cover_url.clone(),
                        },
                    );
                    hist.truncate(120);
                    if let Ok(json) = serde_json::to_string_pretty(&*hist) {
                        let _ = fs::write(&me.history_path, json);
                    }
                }
            }

            let chosen = cover_url
                .or_else(|| me.lookup_cover_url(singer, song, &title))
                .unwrap_or_else(|| fallback_cover.clone());
            let rgba = me.download_image_rgba(&chosen);
            let mut cur = me.current.lock().unwrap();
            if cur.station_id == station_id && cur.stream_title == title {
                cur.cover_url = Some(chosen);
                cur.cover_source_tag = "Обкладинка альбому".to_string();
                if rgba.is_some() {
                    cur.cover_rgba = rgba;
                }
            }
        });
    }

    pub fn refresh_station_page(self: &Arc<Self>, station_id: String, channel_id: u8, fallback_cover: String) {
        let me = Arc::clone(self);
        thread::spawn(move || {
            let url = format!("https://ukr.radio/channel.html?channelID={channel_id}");
            let resp = match me.client.get(&url).send() {
                Ok(r) => r,
                Err(e) => {
                    let rgba = me.download_image_rgba(&fallback_cover);
                    let mut cur = me.current.lock().unwrap();
                    if cur.station_id == station_id {
                        cur.schedule_loaded = true;
                        cur.schedule_error = Some(format!("Помилка з'єднання з ukr.radio: {e}"));
                        if cur.cover_rgba.is_none() {
                            cur.cover_rgba = rgba;
                        }
                    }
                    return;
                }
            };
            let Ok(html) = resp.text() else {
                let mut cur = me.current.lock().unwrap();
                if cur.station_id == station_id {
                    cur.schedule_loaded = true;
                    cur.schedule_error = Some("Не вдалося прочитати сторінку ukr.radio".to_string());
                }
                return;
            };

            let schedule = parse_schedule(&html);
            let on_air = schedule.iter().find(|s| s.is_on_air);

            let prog_title = on_air
                .map(|s| s.title.clone())
                .or_else(|| extract_attr(&html, "data-media-title=\"").map(|s| html_unescape(&s)))
                .unwrap_or_default();
            let prog_time = on_air
                .map(|s| s.time.clone())
                .or_else(|| extract_attr(&html, "data-media-time=\""))
                .unwrap_or_default();
            let prog_pic = on_air
                .and_then(|s| s.cover_url.clone())
                .or_else(|| {
                    extract_attr(&html, "data-media-picture=\"")
                        .map(|p| absolutize_ukr_radio_url(&p))
                });

            let best_cover = prog_pic.unwrap_or_else(|| fallback_cover.clone());
            let rgba = me.download_image_rgba(&best_cover);

            let mut cur = me.current.lock().unwrap();
            if cur.station_id == station_id {
                if !prog_title.is_empty() {
                    cur.program_title = prog_title.clone();
                }
                if !prog_time.is_empty() {
                    cur.program_time = prog_time;
                }
                cur.schedule = schedule;
                cur.schedule_loaded = true;
                cur.schedule_error = None;
                if cur.stream_title.is_empty() {
                    cur.cover_url = Some(best_cover);
                    if rgba.is_some() {
                        cur.cover_rgba = rgba;
                    }
                }
            }
        });
    }

    fn lookup_cover_url(&self, artist: &str, track: &str, full: &str) -> Option<String> {
        let key = full.to_lowercase();
        if let Some(cached) = self.cover_cache.lock().unwrap().get(&key) {
            return cached.clone();
        }

        let query = if !artist.is_empty() && !track.is_empty() {
            format!("{artist} {track}")
        } else {
            full.to_string()
        };

        // 1. iTunes Search API
        let mut found: Option<String> = None;
        let itunes_url = format!(
            "https://itunes.apple.com/search?term={}&entity=song&limit=1",
            urlencoding::encode(&query)
        );
        if let Ok(resp) = self.client.get(&itunes_url).send() {
            if let Ok(val) = resp.json::<serde_json::Value>() {
                if let Some(art) = val["results"][0]["artworkUrl100"].as_str() {
                    found = Some(art.replace("100x100bb", "400x400bb"));
                }
            }
        }

        // 2. Fallback: Deezer Search API
        if found.is_none() {
            let deezer_url = format!(
                "https://api.deezer.com/search?q={}&limit=1",
                urlencoding::encode(&query)
            );
            if let Ok(resp) = self.client.get(&deezer_url).send() {
                if let Ok(val) = resp.json::<serde_json::Value>() {
                    if let Some(art) = val["data"][0]["album"]["cover_medium"]
                        .as_str()
                        .or_else(|| val["data"][0]["album"]["cover"].as_str())
                    {
                        found = Some(art.to_string());
                    }
                }
            }
        }

        self.cover_cache.lock().unwrap().insert(key, found.clone());
        found
    }

    fn download_image_rgba(&self, url: &str) -> Option<(u32, u32, Vec<u8>)> {
        if url.is_empty() {
            return None;
        }
        if let Some(cached) = self.image_cache.lock().unwrap().get(url) {
            return Some(cached.clone());
        }
        let resp = self.client.get(url).send().ok()?;
        let bytes = resp.bytes().ok()?;
        let img = image::load_from_memory(&bytes).ok()?;
        let resized = img.resize_to_fill(256, 256, image::imageops::FilterType::Triangle);
        let rgba = resized.to_rgba8();
        let result = (rgba.width(), rgba.height(), rgba.into_raw());
        self.image_cache
            .lock()
            .unwrap()
            .insert(url.to_string(), result.clone());
        Some(result)
    }

    pub fn clear_history(&self) {
        self.history.lock().unwrap().clear();
        let _ = fs::remove_file(&self.history_path);
    }
}

pub fn split_artist_track(raw: &str) -> (String, String) {
    for sep in [" - ", " — ", " – "] {
        if let Some((a, b)) = raw.split_once(sep) {
            return (a.trim().to_string(), b.trim().to_string());
        }
    }
    (String::new(), raw.trim().to_string())
}

fn extract_attr(html: &str, needle: &str) -> Option<String> {
    let idx = html.find(needle)?;
    let rest = &html[idx + needle.len()..];
    let end = rest.find('"')?;
    let val = &rest[..end];
    if val.is_empty() {
        None
    } else {
        Some(val.to_string())
    }
}

fn absolutize_ukr_radio_url(path: &str) -> String {
    if path.starts_with("http://") || path.starts_with("https://") {
        path.to_string()
    } else if path.starts_with('/') {
        format!("https://ukr.radio{path}")
    } else {
        format!("https://ukr.radio/{path}")
    }
}

fn parse_schedule(html: &str) -> Vec<ProgramScheduleItem> {
    let mut items = Vec::new();

    // Narrow to the main daily timeline container if present (stops before archive/news sections)
    let scoped = if let Some(start) = html.find("verical-timeline-item-list") {
        let rest = &html[start..];
        let end = rest
            .find("news-list")
            .or_else(|| rest.find("speakers-list"))
            .or_else(|| rest.find("radio-broadcast-list"))
            .unwrap_or(rest.len());
        &rest[..end]
    } else {
        html
    };

    // 1. Modern ukr.radio timeline items (`class="verical-timeline-item..."`)
    let mut pos = 0;
    while let Some(found) = scoped[pos..].find("class=\"verical-timeline-item") {
        let start = pos + found;
        // Skip utility sub-classes like verical-timeline-item-list / -time / -title / -image
        let tail = &scoped[start + "class=\"verical-timeline-item".len()..];
        if tail.starts_with('-') && !tail.starts_with("-has-") && !tail.starts_with("-on-air") && !tail.starts_with("-scheduled") {
            pos = start + 26;
            continue;
        }
        let next_item_rel = scoped[start + 26..].find("class=\"verical-timeline-item ");
        let slice_end = next_item_rel
            .map(|r| start + 26 + r)
            .unwrap_or_else(|| (start + 1600).min(scoped.len()));
        let chunk = &scoped[start..slice_end];

        let head_end = chunk.find('>').unwrap_or(chunk.len().min(200));
        let is_on_air = chunk[..head_end].contains("verical-timeline-item-on-air")
            || chunk[..chunk.len().min(300)].contains("verical-timeline-item-on-air");

        let time_range = extract_between(chunk, "verical-timeline-item-time\">", "</div>")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| extract_attr(chunk, "data-media-time=\""));
        let time = time_range.unwrap_or_default();

        let title = extract_attr(chunk, "data-media-title=\"")
            .map(|s| html_unescape(s.trim()))
            .filter(|s| !s.is_empty())
            .or_else(|| {
                extract_between(chunk, "verical-timeline-item-title\">", "</div>")
                    .map(|raw| html_unescape(strip_html_tags(raw).trim()))
            })
            .unwrap_or_default();

        let cover_url = extract_attr(chunk, "src=\"")
            .filter(|s| s.contains("/prog/"))
            .map(|s| absolutize_ukr_radio_url(&s));

        // Filter out archive snippets with HH:MM:SS if we already parsed real HH:MM schedule rows
        let looks_like_clip = time.len() == 8 && time.matches(':').count() == 2;
        if !title.is_empty() && !(looks_like_clip && !items.is_empty()) {
            let dup = items
                .iter()
                .any(|x: &ProgramScheduleItem| x.title == title && x.time == time);
            if !dup {
                items.push(ProgramScheduleItem {
                    time,
                    title,
                    cover_url,
                    is_on_air,
                });
                if items.len() >= 120 {
                    break;
                }
            }
        }
        pos = start + 26;
    }

    // 2. Fallback: legacy `prog-schedule-item` markup
    if items.is_empty() {
        let mut lpos = 0;
        while let Some(found) = html[lpos..].find("prog-schedule-item") {
            let start = lpos + found;
            let slice_end = (start + 900).min(html.len());
            let chunk = &html[start..slice_end];

            let time = extract_between(chunk, "time\">", "<")
                .or_else(|| extract_between(chunk, "prog-time\">", "<"))
                .unwrap_or_default()
                .trim()
                .to_string();
            let title = extract_between(chunk, "title\">", "<")
                .map(str::to_string)
                .or_else(|| extract_attr(chunk, "alt=\""))
                .map(|s| html_unescape(s.trim()))
                .unwrap_or_default();
            let cover_url = extract_attr(chunk, "src=\"")
                .filter(|s| s.contains("/prog/"))
                .map(|s| absolutize_ukr_radio_url(&s));

            if !title.is_empty()
                && !items
                    .iter()
                    .any(|x: &ProgramScheduleItem| x.title == title && x.time == time)
            {
                items.push(ProgramScheduleItem {
                    time,
                    title,
                    cover_url,
                    is_on_air: false,
                });
                if items.len() >= 40 {
                    break;
                }
            }
            lpos = start + 18;
        }
    }
    items
}

fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn extract_between<'a>(text: &'a str, start_pat: &str, end_pat: &str) -> Option<&'a str> {
    let i = text.find(start_pat)?;
    let rest = &text[i + start_pat.len()..];
    let j = rest.find(end_pat)?;
    Some(&rest[..j])
}

fn html_unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
        .replace("&laquo;", "«")
        .replace("&raquo;", "»")
        .replace("&ndash;", "–")
        .replace("&mdash;", "—")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_verical_timeline_schedule_extracts_on_air_and_times() {
        let html = r#"
        <div class="verical-timeline-item-list" data-media-container>
          <div class="verical-timeline-item" data-media-item data-media-time="18:00" data-media-title="Новини">
            <div class="verical-timeline-item-image-holder"><img src="/images/bank/prog/size2/a.png"></div>
            <div class="verical-timeline-item-content-holder">
              <div class="verical-timeline-item-time">18:00 - 18:10</div>
            </div>
          </div>
          <div class="verical-timeline-item verical-timeline-item-has-no-audio verical-timeline-item-on-air" data-media-item data-media-time="19:41" data-media-title="Твій вечір з Радіоточкою">
            <div class="verical-timeline-item-image-holder"><img src="/images/bank/prog/size2/b.png"></div>
            <div class="verical-timeline-item-content-holder">
              <div class="verical-timeline-item-time">19:41 - 21:00</div>
            </div>
          </div>
        </div>
        "#;
        let parsed = parse_schedule(html);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].time, "18:00 - 18:10");
        assert!(!parsed[0].is_on_air);
        assert_eq!(parsed[1].time, "19:41 - 21:00");
        assert_eq!(parsed[1].title, "Твій вечір з Радіоточкою");
        assert!(parsed[1].is_on_air);
    }
}
