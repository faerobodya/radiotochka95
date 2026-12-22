use mdns_sd::{ServiceDaemon, ServiceEvent};
use native_tls::TlsConnector;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{IpAddr, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct CastDevice {
    pub name: String,
    pub model: String,
    pub ip: String,
    pub port: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CastStatus {
    Disconnected,
    Scanning,
    Connecting(String),
    Casting {
        device_name: String,
        station_name: String,
    },
    Error(String),
}

pub struct ChromecastManager {
    pub devices: Arc<Mutex<Vec<CastDevice>>>,
    pub status: Arc<Mutex<CastStatus>>,
    pub tv_volume: Arc<Mutex<f32>>,
    active_session: Arc<Mutex<Option<Arc<CastConnection>>>>,
}

impl ChromecastManager {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            devices: Arc::new(Mutex::new(Vec::new())),
            status: Arc::new(Mutex::new(CastStatus::Disconnected)),
            tv_volume: Arc::new(Mutex::new(0.75)),
            active_session: Arc::new(Mutex::new(None)),
        })
    }

    pub fn scan_lan(self: &Arc<Self>) {
        {
            let mut st = self.status.lock().unwrap();
            if matches!(*st, CastStatus::Disconnected | CastStatus::Error(_)) {
                *st = CastStatus::Scanning;
            }
        }
        let devices = Arc::clone(&self.devices);
        let status = Arc::clone(&self.status);

        thread::spawn(move || {
            let Ok(mdns) = ServiceDaemon::new() else {
                let mut st = status.lock().unwrap();
                if *st == CastStatus::Scanning {
                    *st = CastStatus::Error("mDNS сервіс недоступний".into());
                }
                return;
            };
            let Ok(rx) = mdns.browse("_googlecast._tcp.local.") else {
                let mut st = status.lock().unwrap();
                if *st == CastStatus::Scanning {
                    *st = CastStatus::Disconnected;
                }
                return;
            };

            let start = Instant::now();
            let mut found_list: Vec<CastDevice> = Vec::new();
            while start.elapsed() < Duration::from_secs(4) {
                if let Ok(event) = rx.recv_timeout(Duration::from_millis(200)) {
                    if let ServiceEvent::ServiceResolved(info) = event {
                        let ip = info
                            .get_addresses()
                            .iter()
                            .find_map(|ip| match ip {
                                IpAddr::V4(v4) => Some(v4.to_string()),
                                _ => None,
                            })
                            .unwrap_or_default();
                        if ip.is_empty() {
                            continue;
                        }
                        let friendly = info
                            .get_property_val_str("fn")
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| info.get_fullname().to_string());
                        let model = info
                            .get_property_val_str("md")
                            .unwrap_or("Chromecast")
                            .to_string();
                        let port = info.get_port();

                        if !found_list.iter().any(|d| d.ip == ip && d.port == port) {
                            found_list.push(CastDevice {
                                name: friendly,
                                model,
                                ip,
                                port,
                            });
                            *devices.lock().unwrap() = found_list.clone();
                        }
                    }
                }
            }
            let _ = mdns.shutdown();
            let mut st = status.lock().unwrap();
            if *st == CastStatus::Scanning {
                *st = CastStatus::Disconnected;
            }
        });
    }

    pub fn cast_stream(
        self: &Arc<Self>,
        device: CastDevice,
        stream_url: String,
        station_name: String,
        track_title: String,
        cover_url: String,
    ) {
        self.stop_casting();
        *self.status.lock().unwrap() = CastStatus::Connecting(device.name.clone());

        let me = Arc::clone(self);
        thread::spawn(move || {
            match CastConnection::connect_and_play(
                &device,
                &stream_url,
                &station_name,
                &track_title,
                &cover_url,
            ) {
                Ok(conn) => {
                    *me.active_session.lock().unwrap() = Some(conn);
                    *me.status.lock().unwrap() = CastStatus::Casting {
                        device_name: device.name,
                        station_name,
                    };
                }
                Err(e) => {
                    *me.status.lock().unwrap() = CastStatus::Error(e);
                }
            }
        });
    }

    pub fn set_tv_volume(&self, level: f32) {
        let lvl = level.clamp(0.0, 1.0);
        *self.tv_volume.lock().unwrap() = lvl;
        if let Some(conn) = self.active_session.lock().unwrap().clone() {
            thread::spawn(move || {
                conn.set_volume(lvl);
            });
        }
    }

    pub fn update_now_playing(&self, stream_url: &str, station_name: &str, title: &str, cover_url: &str) {
        if let Some(conn) = self.active_session.lock().unwrap().clone() {
            let su = stream_url.to_string();
            let sn = station_name.to_string();
            let tt = title.to_string();
            let cu = cover_url.to_string();
            thread::spawn(move || {
                conn.load_media(&su, &sn, &tt, &cu);
            });
        }
    }

    pub fn stop_casting(&self) {
        if let Some(conn) = self.active_session.lock().unwrap().take() {
            conn.close();
        }
        let mut st = self.status.lock().unwrap();
        if matches!(*st, CastStatus::Casting { .. } | CastStatus::Connecting(_)) {
            *st = CastStatus::Disconnected;
        }
    }
}

struct CastConnection {
    writer: Mutex<native_tls::TlsStream<TcpStream>>,
    transport_id: Mutex<Option<String>>,
    req_id: AtomicU64,
    closed: AtomicBool,
}

impl CastConnection {
    fn connect_and_play(
        device: &CastDevice,
        stream_url: &str,
        station_name: &str,
        track_title: &str,
        cover_url: &str,
    ) -> Result<Arc<Self>, String> {
        let addr = format!("{}:{}", device.ip, device.port);
        let tcp = TcpStream::connect_timeout(
            &addr.parse().map_err(|e| format!("Невірна адреса {addr}: {e}"))?,
            Duration::from_secs(6),
        )
        .map_err(|e| format!("Не вдалося підключитись до {addr}: {e}"))?;
        let _ = tcp.set_read_timeout(Some(Duration::from_millis(250)));
        let _ = tcp.set_write_timeout(Some(Duration::from_secs(5)));

        let connector = TlsConnector::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(|e| format!("TLS помилка: {e}"))?;

        let tls = connector
            .connect(&device.ip, tcp)
            .map_err(|e| format!("TLS handshake: {e}"))?;

        let conn = Arc::new(Self {
            writer: Mutex::new(tls),
            transport_id: Mutex::new(None),
            req_id: AtomicU64::new(1),
            closed: AtomicBool::new(false),
        });

        // 1. Connect to receiver-0
        conn.send_json(
            "sender-0",
            "receiver-0",
            "urn:x-cast:com.google.cast.tp.connection",
            json!({"type": "CONNECT"}),
        )?;

        // 2. Launch Default Media Receiver (CC1AD845)
        let launch_id = conn.next_req_id();
        conn.send_json(
            "sender-0",
            "receiver-0",
            "urn:x-cast:com.google.cast.receiver",
            json!({
                "type": "LAUNCH",
                "appId": "CC1AD845",
                "requestId": launch_id
            }),
        )?;

        // Wait up to 8s for transportId in RECEIVER_STATUS
        let start = Instant::now();
        let mut transport: Option<String> = None;
        while start.elapsed() < Duration::from_secs(8) {
            if let Some(msg) = conn.try_read_message() {
                if msg.namespace == "urn:x-cast:com.google.cast.tp.heartbeat"
                    && msg.payload.contains("\"PING\"")
                {
                    let _ = conn.send_json(
                        "sender-0",
                        "receiver-0",
                        "urn:x-cast:com.google.cast.tp.heartbeat",
                        json!({"type": "PONG"}),
                    );
                } else if msg.namespace == "urn:x-cast:com.google.cast.receiver" {
                    if let Ok(v) = serde_json::from_str::<Value>(&msg.payload) {
                        if let Some(apps) = v["status"]["applications"].as_array() {
                            for app in apps {
                                if app["appId"].as_str() == Some("CC1AD845") {
                                    if let Some(tid) = app["transportId"].as_str() {
                                        transport = Some(tid.to_string());
                                    }
                                }
                            }
                        }
                    }
                    if transport.is_some() {
                        break;
                    }
                }
            }
        }

        let tid = transport.ok_or_else(|| "Chromecast не запустив медіа-приймач".to_string())?;
        *conn.transport_id.lock().unwrap() = Some(tid.clone());

        // 3. Connect to transportId
        conn.send_json(
            "sender-0",
            &tid,
            "urn:x-cast:com.google.cast.tp.connection",
            json!({"type": "CONNECT"}),
        )?;

        // 4. Load radio stream
        conn.load_media(stream_url, station_name, track_title, cover_url);

        // 5. Keepalive heartbeat + incoming read loop
        let hb_conn = Arc::clone(&conn);
        thread::spawn(move || {
            let mut last_ping = Instant::now();
            while !hb_conn.closed.load(Ordering::Relaxed) {
                if last_ping.elapsed() >= Duration::from_secs(5) {
                    last_ping = Instant::now();
                    if hb_conn
                        .send_json(
                            "sender-0",
                            "receiver-0",
                            "urn:x-cast:com.google.cast.tp.heartbeat",
                            json!({"type": "PING"}),
                        )
                        .is_err()
                    {
                        break;
                    }
                }
                if let Some(msg) = hb_conn.try_read_message() {
                    if msg.namespace == "urn:x-cast:com.google.cast.tp.heartbeat"
                        && msg.payload.contains("\"PING\"")
                    {
                        let _ = hb_conn.send_json(
                            "sender-0",
                            "receiver-0",
                            "urn:x-cast:com.google.cast.tp.heartbeat",
                            json!({"type": "PONG"}),
                        );
                    }
                }
                thread::sleep(Duration::from_millis(120));
            }
        });

        Ok(conn)
    }

    fn load_media(&self, stream_url: &str, station_name: &str, track_title: &str, cover_url: &str) {
        let Some(tid) = self.transport_id.lock().unwrap().clone() else {
            return;
        };
        let req = self.next_req_id();
        let title = if track_title.trim().is_empty() {
            station_name
        } else {
            track_title
        };
        let mut images = Vec::new();
        if !cover_url.trim().is_empty() {
            images.push(json!({"url": cover_url}));
        }
        let _ = self.send_json(
            "sender-0",
            &tid,
            "urn:x-cast:com.google.cast.media",
            json!({
                "type": "LOAD",
                "requestId": req,
                "autoplay": true,
                "media": {
                    "contentId": stream_url,
                    "contentType": "audio/mpeg",
                    "streamType": "LIVE",
                    "metadata": {
                        "metadataType": 3,
                        "title": title,
                        "artist": station_name,
                        "albumName": "Суспільне Радіо • Радіо-Точка 95",
                        "images": images
                    }
                }
            }),
        );
    }

    fn set_volume(&self, level: f32) {
        let req = self.next_req_id();
        let _ = self.send_json(
            "sender-0",
            "receiver-0",
            "urn:x-cast:com.google.cast.receiver",
            json!({
                "type": "SET_VOLUME",
                "requestId": req,
                "volume": { "level": level }
            }),
        );
    }

    fn close(&self) {
        self.closed.store(true, Ordering::Relaxed);
        let req = self.next_req_id();
        let _ = self.send_json(
            "sender-0",
            "receiver-0",
            "urn:x-cast:com.google.cast.receiver",
            json!({
                "type": "STOP",
                "requestId": req
            }),
        );
    }

    fn next_req_id(&self) -> u64 {
        self.req_id.fetch_add(1, Ordering::Relaxed)
    }

    fn send_json(&self, src: &str, dst: &str, ns: &str, payload: Value) -> Result<(), String> {
        let payload_str = payload.to_string();
        let pb = encode_cast_message(src, dst, ns, &payload_str);
        let len_prefix = (pb.len() as u32).to_be_bytes();
        let mut w = self.writer.lock().unwrap();
        w.write_all(&len_prefix)
            .and_then(|_| w.write_all(&pb))
            .and_then(|_| w.flush())
            .map_err(|e| format!("Cast send: {e}"))
    }

    fn try_read_message(&self) -> Option<DecodedCastMessage> {
        let mut w = self.writer.lock().unwrap();
        let mut len_buf = [0u8; 4];
        if w.read_exact(&mut len_buf).is_err() {
            return None;
        }
        let len = u32::from_be_bytes(len_buf) as usize;
        if len == 0 || len > 512 * 1024 {
            return None;
        }
        let mut body = vec![0u8; len];
        if w.read_exact(&mut body).is_err() {
            return None;
        }
        decode_cast_message(&body)
    }
}

struct DecodedCastMessage {
    namespace: String,
    payload: String,
}

fn write_varint(out: &mut Vec<u8>, mut val: u64) {
    loop {
        let mut byte = (val & 0x7F) as u8;
        val >>= 7;
        if val != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if val == 0 {
            break;
        }
    }
}

fn write_pb_string(out: &mut Vec<u8>, field_num: u32, s: &str) {
    write_varint(out, ((field_num << 3) | 2) as u64);
    write_varint(out, s.len() as u64);
    out.extend_from_slice(s.as_bytes());
}

fn encode_cast_message(src: &str, dst: &str, ns: &str, payload: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(64 + payload.len());
    // field 1: protocol_version = 0
    write_varint(&mut out, (1 << 3) | 0);
    write_varint(&mut out, 0);
    // field 2: source_id
    write_pb_string(&mut out, 2, src);
    // field 3: destination_id
    write_pb_string(&mut out, 3, dst);
    // field 4: namespace
    write_pb_string(&mut out, 4, ns);
    // field 5: payload_type = 0 (STRING)
    write_varint(&mut out, (5 << 3) | 0);
    write_varint(&mut out, 0);
    // field 6: payload_utf8
    write_pb_string(&mut out, 6, payload);
    out
}

fn read_varint(data: &[u8], pos: &mut usize) -> Option<u64> {
    let mut res = 0u64;
    let mut shift = 0u32;
    while *pos < data.len() {
        let b = data[*pos];
        *pos += 1;
        res |= ((b & 0x7F) as u64) << shift;
        if (b & 0x80) == 0 {
            return Some(res);
        }
        shift += 7;
        if shift > 63 {
            return None;
        }
    }
    None
}

fn decode_cast_message(data: &[u8]) -> Option<DecodedCastMessage> {
    let mut pos = 0usize;
    let mut namespace = String::new();
    let mut payload = String::new();

    while pos < data.len() {
        let tag = read_varint(data, &mut pos)?;
        let field = tag >> 3;
        let wire = tag & 0x07;
        match wire {
            0 => {
                let _ = read_varint(data, &mut pos)?;
            }
            2 => {
                let len = read_varint(data, &mut pos)? as usize;
                if pos + len > data.len() {
                    return None;
                }
                let slice = &data[pos..pos + len];
                pos += len;
                if field == 4 {
                    namespace = String::from_utf8_lossy(slice).to_string();
                } else if field == 6 {
                    payload = String::from_utf8_lossy(slice).to_string();
                }
            }
            _ => break,
        }
    }

    Some(DecodedCastMessage { namespace, payload })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cast_message_roundtrip() {
        let encoded = encode_cast_message(
            "sender-0",
            "receiver-0",
            "urn:x-cast:com.google.cast.receiver",
            "{\"type\":\"PING\"}",
        );
        let decoded = decode_cast_message(&encoded).expect("valid cast frame");
        assert_eq!(decoded.namespace, "urn:x-cast:com.google.cast.receiver");
        assert_eq!(decoded.payload, "{\"type\":\"PING\"}");
    }
}
