use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RealtoneFormat {
    Mp3FrameSlice,
    WavPhone16k,
}

/// Slice clean MPEG-1/2 Layer III frames by start & duration seconds (for feature phones!)
pub fn make_mp3_realtone(
    src_mp3: &Path,
    out_dir: &Path,
    start_sec: f32,
    duration_sec: f32,
) -> Result<(PathBuf, u64), String> {
    let bytes = fs::read(src_mp3).map_err(|e| format!("Не вдалося прочитати MP3: {e}"))?;
    let _ = fs::create_dir_all(out_dir);

    let stem = src_mp3
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("realtone");
    let dst_path = out_dir.join(format!("RINGTONE_{stem}.mp3"));

    let mut pos = skip_id3v2(&bytes);
    let mut elapsed = 0.0f64;
    let end_sec = (start_sec + duration_sec) as f64;
    let mut out_bytes = Vec::new();

    while pos + 4 <= bytes.len() {
        if let Some((frame_len, frame_dur)) = parse_mp3_frame_header(&bytes[pos..]) {
            if pos + frame_len > bytes.len() {
                break;
            }
            if elapsed >= start_sec as f64 && elapsed <= end_sec {
                out_bytes.extend_from_slice(&bytes[pos..pos + frame_len]);
            }
            elapsed += frame_dur;
            pos += frame_len;
            if elapsed > end_sec {
                break;
            }
        } else {
            pos += 1;
        }
    }

    if out_bytes.is_empty() {
        return Err("Не знайдено MP3-фреймів у вибраному діапазоні".into());
    }

    let len = out_bytes.len() as u64;
    fs::write(&dst_path, out_bytes).map_err(|e| format!("Помилка запису MP3 ріалтону: {e}"))?;
    Ok((dst_path, len))
}

/// Decode MP3 -> slice -> optional Lo-Fi phone speaker boost -> mono 16kHz 16-bit WAV
pub fn make_wav_realtone(
    src_mp3: &Path,
    out_dir: &Path,
    start_sec: f32,
    duration_sec: f32,
    lofi_speaker_boost: bool,
) -> Result<(PathBuf, u64), String> {
    let file = File::open(src_mp3).map_err(|e| format!("Не вдалося відкрити файл: {e}"))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp3");

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| format!("Формат не розпізнано: {e}"))?;

    let mut format = probed.format;
    let track = format
        .default_track()
        .ok_or_else(|| "Аудіо-доріжка не знайдена".to_string())?;
    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("Декодер: {e}"))?;

    let mut mono_samples: Vec<f32> = Vec::new();
    let mut src_rate = 44100u32;
    let mut sbuf: Option<SampleBuffer<f32>> = None;

    while let Ok(pkt) = format.next_packet() {
        if pkt.track_id() != track_id {
            continue;
        }
        if let Ok(decoded) = decoder.decode(&pkt) {
            let spec = *decoded.spec();
            src_rate = spec.rate;
            if sbuf.is_none() {
                sbuf = Some(SampleBuffer::<f32>::new(decoded.capacity() as u64, spec));
            }
            let sb = sbuf.as_mut().unwrap();
            sb.copy_interleaved_ref(decoded);
            let ch = spec.channels.count().max(1);
            for frame in sb.samples().chunks_exact(ch) {
                let sum: f32 = frame.iter().sum();
                mono_samples.push(sum / ch as f32);
            }
        }
    }

    if mono_samples.is_empty() {
        return Err("Файл не містить аудіо".into());
    }

    let start_idx = ((start_sec * src_rate as f32) as usize).min(mono_samples.len().saturating_sub(1));
    let want_len = (duration_sec * src_rate as f32) as usize;
    let end_idx = (start_idx + want_len).min(mono_samples.len());
    let slice = &mono_samples[start_idx..end_idx];

    if slice.is_empty() {
        return Err("Вибраний початок виходить за межі пісні".into());
    }

    // Resample cleanly to 16000 Hz mono for classic 2000s feature phones
    let target_rate = 16000u32;
    let out_len = ((slice.len() as f64) * (target_rate as f64 / src_rate as f64)) as usize;
    let mut resampled = Vec::with_capacity(out_len.max(1));

    let mut hp_prev_x = 0.0f32;
    let mut hp_prev_y = 0.0f32;

    for i in 0..out_len {
        let src_pos = (i as f64) * (src_rate as f64 / target_rate as f64);
        let i0 = (src_pos as usize).min(slice.len() - 1);
        let i1 = (i0 + 1).min(slice.len() - 1);
        let frac = (src_pos - i0 as f64) as f32;
        let mut s = slice[i0] + (slice[i1] - slice[i0]) * frac;

        if lofi_speaker_boost {
            // High-pass ~300 Hz + warm phone loudness boost
            let hp = 0.90 * (hp_prev_y + s - hp_prev_x);
            hp_prev_x = s;
            hp_prev_y = hp;
            s = (hp * 2.6).tanh() * 0.92;
        }

        // Smooth 0.15s fade-in / fade-out
        let fade_n = (target_rate as f32 * 0.15) as usize;
        if i < fade_n {
            s *= i as f32 / fade_n.max(1) as f32;
        } else if out_len - i < fade_n {
            s *= (out_len - i) as f32 / fade_n.max(1) as f32;
        }

        resampled.push((s.clamp(-1.0, 1.0) * 32767.0) as i16);
    }

    let _ = fs::create_dir_all(out_dir);
    let stem = src_mp3
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("realtone");
    let dst_path = out_dir.join(format!("RINGTONE_{stem}.wav"));

    let data_bytes = (resampled.len() * 2) as u32;
    let mut f = File::create(&dst_path).map_err(|e| format!("Не вдалося створити WAV: {e}"))?;
    f.write_all(b"RIFF").ok();
    f.write_all(&(36 + data_bytes).to_le_bytes()).ok();
    f.write_all(b"WAVEfmt ").ok();
    f.write_all(&16u32.to_le_bytes()).ok(); // PCM chunk size
    f.write_all(&1u16.to_le_bytes()).ok(); // PCM format
    f.write_all(&1u16.to_le_bytes()).ok(); // Mono
    f.write_all(&target_rate.to_le_bytes()).ok();
    f.write_all(&(target_rate * 2).to_le_bytes()).ok();
    f.write_all(&2u16.to_le_bytes()).ok();
    f.write_all(&16u16.to_le_bytes()).ok();
    f.write_all(b"data").ok();
    f.write_all(&data_bytes.to_le_bytes()).ok();
    for sample in resampled {
        let _ = f.write_all(&sample.to_le_bytes());
    }
    let _ = f.flush();

    Ok((dst_path, 44 + data_bytes as u64))
}

pub fn copy_to_target_folder(src: &Path, dst_dir: &Path) -> Result<PathBuf, String> {
    let _ = fs::create_dir_all(dst_dir);
    let name = src
        .file_name()
        .ok_or_else(|| "Невірна назва файлу".to_string())?;
    let dst = dst_dir.join(name);
    fs::copy(src, &dst).map_err(|e| format!("Помилка копіювання: {e}"))?;
    Ok(dst)
}

pub fn detect_phone_storage_roots() -> Vec<PathBuf> {
    let mut found = Vec::new();
    for letter in b'D'..=b'Z' {
        let root = PathBuf::from(format!("{}:\\", letter as char));
        if root.exists() {
            // Prefer USB/SD cards with typical phone folders or any removable drive
            for sub in ["Sounds", "Music", "Audio", "Ringtones", "MP3", ""] {
                let cand = if sub.is_empty() {
                    root.clone()
                } else {
                    root.join(sub)
                };
                if cand.exists() {
                    found.push(cand);
                    break;
                }
            }
        }
    }
    found
}

pub fn launch_windows_bluetooth_wizard(highlight_file: Option<&Path>) {
    let _ = std::process::Command::new(r"C:\Windows\System32\fsquirt.exe").spawn();
    if let Some(file) = highlight_file {
        let _ = std::process::Command::new("explorer.exe")
            .arg(format!("/select,{}", file.display()))
            .spawn();
    }
}

fn skip_id3v2(data: &[u8]) -> usize {
    if data.len() >= 10 && &data[0..3] == b"ID3" {
        let size = ((data[6] as usize & 0x7F) << 21)
            | ((data[7] as usize & 0x7F) << 14)
            | ((data[8] as usize & 0x7F) << 7)
            | (data[9] as usize & 0x7F);
        (10 + size).min(data.len())
    } else {
        0
    }
}

fn parse_mp3_frame_header(b: &[u8]) -> Option<(usize, f64)> {
    if b.len() < 4 || b[0] != 0xFF || (b[1] & 0xE0) != 0xE0 {
        return None;
    }
    let ver_bits = (b[1] >> 3) & 0x03;
    let layer_bits = (b[1] >> 1) & 0x03;
    if ver_bits == 1 || layer_bits != 1 {
        // Require Layer III (MP3)
        return None;
    }
    let br_idx = (b[2] >> 4) & 0x0F;
    let sr_idx = (b[2] >> 2) & 0x03;
    let pad = ((b[2] >> 1) & 0x01) as usize;
    if br_idx == 0 || br_idx == 15 || sr_idx == 3 {
        return None;
    }

    let is_mpeg1 = ver_bits == 3;
    let bitrates_v1 = [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0];
    let bitrates_v2 = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0];
    let kbps = if is_mpeg1 {
        bitrates_v1[br_idx as usize]
    } else {
        bitrates_v2[br_idx as usize]
    };

    let sr_base = match sr_idx {
        0 => 44100,
        1 => 48000,
        2 => 32000,
        _ => return None,
    };
    let sample_rate = match ver_bits {
        3 => sr_base,
        2 => sr_base / 2,
        0 => sr_base / 4,
        _ => return None,
    };

    let samples_per_frame = if is_mpeg1 { 1152 } else { 576 };
    let frame_len = if is_mpeg1 {
        (144 * kbps * 1000) / sample_rate + pad
    } else {
        (72 * kbps * 1000) / sample_rate + pad
    };

    if frame_len < 16 {
        return None;
    }
    Some((frame_len, samples_per_frame as f64 / sample_rate as f64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mp3_header_parser_validates_192kbps_44k() {
        // MPEG-1 Layer III, 192 kbps (idx 11 = 0xB), 44100 Hz (idx 0), no padding
        let hdr = [0xFF, 0xFB, 0xB0, 0x00];
        let (len, dur) = parse_mp3_frame_header(&hdr).expect("valid mp3 hdr");
        assert_eq!(len, (144 * 192_000) / 44100);
        assert!((dur - 1152.0 / 44100.0).abs() < 1e-6);
    }
}
