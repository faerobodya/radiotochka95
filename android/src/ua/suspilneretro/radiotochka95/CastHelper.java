package ua.suspilneretro.radiotochka95;

import android.os.Build;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.security.cert.X509Certificate;

import javax.net.ssl.SSLContext;
import javax.net.ssl.SSLSocket;
import javax.net.ssl.TrustManager;
import javax.net.ssl.X509TrustManager;

/**
 * Pure Java Chromecast CastV2 client — enabled strictly on Android 10+ (API 29+).
 */
public class CastHelper {
    public interface Callback {
        void onCastStatus(String msg);
    }

    private SSLSocket sock;
    private OutputStream out;
    private InputStream in;
    private volatile boolean running = false;
    private String transportId = null;
    private int reqId = 1;

    public static boolean isSupportedOnDevice() {
        return Build.VERSION.SDK_INT >= 29;
    }

    public void castStream(final String ip, final String streamUrl, final String stationName, final String title, final Callback cb) {
        if (!isSupportedOnDevice()) {
            cb.onCastStatus("Chromecast доступний лише з Android 10+");
            return;
        }
        stopCasting();
        cb.onCastStatus("Підключення до " + ip + ":8009...");
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    TrustManager[] tm = new TrustManager[] {
                        new X509TrustManager() {
                            public X509Certificate[] getAcceptedIssuers() { return new X509Certificate[0]; }
                            public void checkClientTrusted(X509Certificate[] c, String a) {}
                            public void checkServerTrusted(X509Certificate[] c, String a) {}
                        }
                    };
                    SSLContext sc = SSLContext.getInstance("TLS");
                    sc.init(null, tm, new java.security.SecureRandom());

                    Socket raw = new Socket();
                    raw.connect(new InetSocketAddress(ip.trim(), 8009), 5000);
                    raw.setSoTimeout(300);
                    sock = (SSLSocket) sc.getSocketFactory().createSocket(raw, ip.trim(), 8009, true);
                    sock.startHandshake();
                    out = sock.getOutputStream();
                    in = sock.getInputStream();
                    running = true;

                    sendJson("sender-0", "receiver-0", "urn:x-cast:com.google.cast.tp.connection", "{\"type\":\"CONNECT\"}");
                    int lid = reqId++;
                    sendJson("sender-0", "receiver-0", "urn:x-cast:com.google.cast.receiver",
                            "{\"type\":\"LAUNCH\",\"appId\":\"CC1AD845\",\"requestId\":" + lid + "}");

                    long deadline = System.currentTimeMillis() + 8000;
                    transportId = null;
                    while (System.currentTimeMillis() < deadline && running && transportId == null) {
                        String[] msg = tryReadMessage();
                        if (msg != null) {
                            if ("urn:x-cast:com.google.cast.tp.heartbeat".equals(msg[0]) && msg[1].contains("PING")) {
                                sendJson("sender-0", "receiver-0", "urn:x-cast:com.google.cast.tp.heartbeat", "{\"type\":\"PONG\"}");
                            } else if ("urn:x-cast:com.google.cast.receiver".equals(msg[0])) {
                                try {
                                    JSONObject obj = new JSONObject(msg[1]);
                                    JSONObject st = obj.optJSONObject("status");
                                    if (st != null) {
                                        JSONArray apps = st.optJSONArray("applications");
                                        if (apps != null) {
                                            for (int i = 0; i < apps.length(); i++) {
                                                JSONObject app = apps.getJSONObject(i);
                                                if ("CC1AD845".equals(app.optString("appId"))) {
                                                    transportId = app.optString("transportId", null);
                                                }
                                            }
                                        }
                                    }
                                } catch (Exception ignored) {}
                            }
                        }
                    }

                    if (transportId == null) {
                        cb.onCastStatus("ТБ не запустив медіа-приймач");
                        stopCasting();
                        return;
                    }

                    sendJson("sender-0", transportId, "urn:x-cast:com.google.cast.tp.connection", "{\"type\":\"CONNECT\"}");
                    JSONObject meta = new JSONObject();
                    meta.put("metadataType", 3);
                    meta.put("title", (title != null && title.length() > 0) ? title : stationName);
                    meta.put("artist", stationName);
                    meta.put("albumName", "Радіо-Точка 95");
                    JSONObject media = new JSONObject();
                    media.put("contentId", streamUrl);
                    media.put("contentType", "audio/mpeg");
                    media.put("streamType", "LIVE");
                    media.put("metadata", meta);
                    JSONObject load = new JSONObject();
                    load.put("type", "LOAD");
                    load.put("requestId", reqId++);
                    load.put("autoplay", true);
                    load.put("media", media);
                    sendJson("sender-0", transportId, "urn:x-cast:com.google.cast.media", load.toString());

                    cb.onCastStatus("📺 Трансляція на " + ip + " (" + stationName + ")");

                    long lastPing = System.currentTimeMillis();
                    while (running) {
                        if (System.currentTimeMillis() - lastPing > 5000) {
                            lastPing = System.currentTimeMillis();
                            sendJson("sender-0", "receiver-0", "urn:x-cast:com.google.cast.tp.heartbeat", "{\"type\":\"PING\"}");
                        }
                        String[] m = tryReadMessage();
                        if (m != null && "urn:x-cast:com.google.cast.tp.heartbeat".equals(m[0]) && m[1].contains("PING")) {
                            sendJson("sender-0", "receiver-0", "urn:x-cast:com.google.cast.tp.heartbeat", "{\"type\":\"PONG\"}");
                        }
                        Thread.sleep(150);
                    }
                } catch (Exception e) {
                    if (running) cb.onCastStatus("Помилка ТБ: " + e.getMessage());
                }
            }
        }).start();
    }

    public synchronized void stopCasting() {
        running = false;
        if (out != null) {
            try {
                sendJson("sender-0", "receiver-0", "urn:x-cast:com.google.cast.receiver", "{\"type\":\"STOP\",\"requestId\":" + (reqId++) + "}");
            } catch (Exception ignored) {}
        }
        if (sock != null) {
            try { sock.close(); } catch (Exception ignored) {}
            sock = null;
        }
        out = null;
        in = null;
    }

    private synchronized void sendJson(String src, String dst, String ns, String payload) throws Exception {
        if (out == null) return;
        ByteArrayOutputStream pb = new ByteArrayOutputStream();
        writeVarint(pb, (1 << 3) | 0); writeVarint(pb, 0);
        writePbStr(pb, 2, src);
        writePbStr(pb, 3, dst);
        writePbStr(pb, 4, ns);
        writeVarint(pb, (5 << 3) | 0); writeVarint(pb, 0);
        writePbStr(pb, 6, payload);
        byte[] body = pb.toByteArray();
        int len = body.length;
        out.write(new byte[] { (byte) (len >> 24), (byte) (len >> 16), (byte) (len >> 8), (byte) len });
        out.write(body);
        out.flush();
    }

    private String[] tryReadMessage() {
        try {
            byte[] lb = new byte[4];
            if (!readExact(lb, 4)) return null;
            int len = ((lb[0] & 0xFF) << 24) | ((lb[1] & 0xFF) << 16) | ((lb[2] & 0xFF) << 8) | (lb[3] & 0xFF);
            if (len <= 0 || len > 512 * 1024) return null;
            byte[] body = new byte[len];
            if (!readExact(body, len)) return null;
            int pos = 0;
            String ns = "";
            String pl = "";
            while (pos < body.length) {
                int tag = readVarint(body, pos);
                pos += varintLen(body, pos);
                int field = tag >> 3;
                int wire = tag & 7;
                if (wire == 0) {
                    pos += varintLen(body, pos);
                } else if (wire == 2) {
                    int flen = readVarint(body, pos);
                    pos += varintLen(body, pos);
                    if (pos + flen > body.length) break;
                    String s = new String(body, pos, flen, "UTF-8");
                    if (field == 4) ns = s;
                    else if (field == 6) pl = s;
                    pos += flen;
                } else break;
            }
            return new String[] { ns, pl };
        } catch (Exception e) {
            return null;
        }
    }

    private boolean readExact(byte[] b, int n) throws Exception {
        int got = 0;
        while (got < n) {
            int r = in.read(b, got, n - got);
            if (r <= 0) return false;
            got += r;
        }
        return true;
    }

    private static void writePbStr(ByteArrayOutputStream o, int field, String s) throws Exception {
        byte[] b = s.getBytes("UTF-8");
        writeVarint(o, (field << 3) | 2);
        writeVarint(o, b.length);
        o.write(b);
    }

    private static void writeVarint(ByteArrayOutputStream o, int v) {
        while (true) {
            int b = v & 0x7F;
            v >>>= 7;
            if (v != 0) b |= 0x80;
            o.write(b);
            if (v == 0) break;
        }
    }

    private static int readVarint(byte[] d, int p) {
        int res = 0, shift = 0;
        while (p < d.length) {
            int b = d[p++] & 0xFF;
            res |= (b & 0x7F) << shift;
            if ((b & 0x80) == 0) break;
            shift += 7;
        }
        return res;
    }

    private static int varintLen(byte[] d, int p) {
        int n = 0;
        while (p + n < d.length) {
            if ((d[p + n] & 0x80) == 0) return n + 1;
            n++;
        }
        return n;
    }
}
