package ua.suspilneretro.radiotochka95tv;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Intent;
import android.media.AudioManager;
import android.media.MediaPlayer;
import android.os.Binder;
import android.os.Build;
import android.os.IBinder;
import android.os.PowerManager;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URL;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Date;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class RadioTvService extends Service {
    // {Name, StreamURL, SubLabel, SuspilneChannelIdOrEmpty, TavrSlugOrEmpty, IsRuIndependent}
    public static final String[][] STATIONS = new String[][] {
        {"Радіоточка", "http://radio.ukr.radio:8000/ur5-mp3", "ДРТ-1 • 192K", "5", "", "0"},
        {"Укр. Радіо УР-1", "http://radio.ukr.radio:8000/ur1-mp3", "105.0 FM • 192K", "1", "", "0"},
        {"Радіо Промінь", "http://radio.ukr.radio:8000/ur2-mp3", "97.2 FM • 192K", "2", "", "0"},
        {"Радіо Культура", "http://radio.ukr.radio:8000/ur3-mp3", "97.6 FM • 192K", "3", "", "0"},
        {"Тиса-ФМ", "http://radio.ukr.radio:8000/tysafm-mp3", "103.0 FM • 192K", "8", "", "0"},
        {"RUI (УР-4)", "http://radio.ukr.radio:8000/ur4-mp3", "УР-4 • 192K", "4", "", "0"},
        {"Хіт ФМ", "http://online.hitfm.ua/HitFM", "96.4 FM • 128K", "", "hit", "0"},
        {"Radio ROKS", "http://online.radioroks.ua/RadioROKS", "103.6 FM • 128K", "", "roks", "0"},
        {"FaeroFM", "http://potok.faero.top/", "Retro • 192K", "", "", "0"},
        {"RFI Русский", "http://rfienrusse64k.ice.infomaniak.ch/rfienrusse-64.mp3", "Незалежне • 64K", "", "", "1"},
        {"Радио Свобода", "http://stream.radiojar.com/hcrb063nn3quv", "Незалежне • WEB", "", "", "1"}
    };

    private static final String CHANNEL_ID = "rt95_tv_channel";

    private final IBinder binder = new LocalBinder();
    private MediaPlayer player;
    private volatile int generation = 0;
    private volatile boolean isPlaying = false;
    private volatile int currentStationIdx = 0;
    private volatile String currentTrack = "";
    private volatile String currentProgram = "";
    private volatile String statusText = "СТОП";
    private final ArrayList<String> history = new ArrayList<String>();

    public class LocalBinder extends Binder {
        public RadioTvService getService() {
            return RadioTvService.this;
        }
    }

    @Override
    public IBinder onBind(Intent intent) {
        return binder;
    }

    @Override
    public void onDestroy() {
        stopPlayback();
        super.onDestroy();
    }

    public synchronized void playStation(final int idx) {
        if (idx < 0 || idx >= STATIONS.length) return;
        stopPlayback();
        currentStationIdx = idx;
        final int myGen = ++generation;
        final String stName = STATIONS[idx][0];
        final String streamUrl = STATIONS[idx][1];
        final String susCid = STATIONS[idx][3];
        final String tavrSlug = STATIONS[idx][4];

        statusText = "ПІДКЛЮЧЕННЯ...";
        currentTrack = "";
        currentProgram = "";
        startForegroundCompat(stName);

        try {
            player = new MediaPlayer();
            player.setAudioStreamType(AudioManager.STREAM_MUSIC);
            player.setWakeMode(getApplicationContext(), PowerManager.PARTIAL_WAKE_LOCK);
            player.setDataSource(streamUrl);
            player.setOnPreparedListener(new MediaPlayer.OnPreparedListener() {
                @Override
                public void onPrepared(MediaPlayer mp) {
                    if (generation != myGen) return;
                    mp.start();
                    isPlaying = true;
                    statusText = "В ЕФІРІ (192K)";
                }
            });
            player.setOnErrorListener(new MediaPlayer.OnErrorListener() {
                @Override
                public boolean onError(MediaPlayer mp, int what, int extra) {
                    if (generation == myGen) {
                        statusText = "ПОМИЛКА (" + what + ")";
                        isPlaying = false;
                    }
                    return true;
                }
            });
            player.prepareAsync();
        } catch (Exception e) {
            statusText = "ПОМИЛКА: " + e.getMessage();
        }

        new Thread(new Runnable() {
            @Override
            public void run() {
                metadataLoop(myGen, stName, streamUrl, susCid, tavrSlug);
            }
        }).start();
    }

    public synchronized void stopPlayback() {
        generation++;
        isPlaying = false;
        statusText = "СТОП";
        if (player != null) {
            try { player.stop(); } catch (Exception ignored) {}
            try { player.release(); } catch (Exception ignored) {}
            player = null;
        }
        stopForeground(true);
    }

    private void metadataLoop(int myGen, String stName, String streamUrl, String susCid, String tavrSlug) {
        // Fetch Suspilne program once immediately
        if (!susCid.isEmpty()) {
            fetchSuspilneProgram(myGen, susCid);
        }
        while (generation == myGen) {
            if (!tavrSlug.isEmpty()) {
                fetchTavrTrack(myGen, stName, tavrSlug);
            } else {
                probeIcyOnce(myGen, stName, streamUrl);
            }
            for (int w = 0; w < 20 && generation == myGen; w++) {
                try { Thread.sleep(1000); } catch (Exception ignored) {}
            }
            if (!susCid.isEmpty() && generation == myGen) {
                fetchSuspilneProgram(myGen, susCid);
            }
        }
    }

    private void fetchSuspilneProgram(int myGen, String cid) {
        HttpURLConnection conn = null;
        try {
            URL u = new URL("https://ukr.radio/channel.html?channelID=" + cid);
            conn = (HttpURLConnection) u.openConnection();
            conn.setConnectTimeout(7000);
            conn.setReadTimeout(10000);
            conn.setRequestProperty("User-Agent", "Radiotochka95TV/1.3");
            if (conn.getResponseCode() != 200) return;

            BufferedReader br = new BufferedReader(new InputStreamReader(conn.getInputStream(), "UTF-8"));
            StringBuilder sb = new StringBuilder();
            String line;
            boolean insideTimeline = false;
            while ((line = br.readLine()) != null && sb.length() < 260000) {
                if (line.contains("verical-timeline-item-list")) insideTimeline = true;
                if (insideTimeline) sb.append(line).append('\n');
                if (insideTimeline && line.contains("news-list")) break;
            }
            br.close();
            if (generation != myGen) return;

            String html = sb.toString();
            int onAirIdx = html.indexOf("verical-timeline-item-on-air");
            if (onAirIdx >= 0) {
                int end = Math.min(html.length(), onAirIdx + 700);
                String chunk = html.substring(onAirIdx, end);
                Matcher mt = Pattern.compile("data-media-title=\"([^\"]+)\"").matcher(chunk);
                if (mt.find()) {
                    String prog = unescape(mt.group(1));
                    currentProgram = prog;
                }
            } else {
                Matcher mt = Pattern.compile("data-media-title=\"([^\"]+)\"").matcher(html);
                if (mt.find()) {
                    currentProgram = unescape(mt.group(1));
                }
            }
        } catch (Exception ignored) {
        } finally {
            if (conn != null) conn.disconnect();
        }
    }

    private void fetchTavrTrack(int myGen, String stName, String slug) {
        HttpURLConnection conn = null;
        try {
            URL u = new URL("https://o.tavr.media/" + slug);
            conn = (HttpURLConnection) u.openConnection();
            conn.setConnectTimeout(6000);
            conn.setReadTimeout(6000);
            if (conn.getResponseCode() != 200) return;
            BufferedReader br = new BufferedReader(new InputStreamReader(conn.getInputStream(), "UTF-8"));
            StringBuilder sb = new StringBuilder();
            String line;
            while ((line = br.readLine()) != null) sb.append(line);
            br.close();
            if (generation != myGen) return;

            JSONArray arr = new JSONArray(sb.toString());
            if (arr.length() > 0) {
                JSONObject first = arr.getJSONObject(0);
                String singer = first.optString("singer", "").trim();
                String song = first.optString("song", "").trim();
                String title = (!singer.isEmpty() && !song.isEmpty()) ? (singer + " - " + song) : (singer + song);
                if (!title.isEmpty() && !title.equals(currentTrack)) {
                    currentTrack = title;
                    pushHistory(stName, title);
                }
            }
        } catch (Exception ignored) {
        } finally {
            if (conn != null) conn.disconnect();
        }
    }

    private void probeIcyOnce(int myGen, String stName, String streamUrl) {
        HttpURLConnection conn = null;
        try {
            URL u = new URL(streamUrl);
            conn = (HttpURLConnection) u.openConnection();
            conn.setRequestProperty("Icy-MetaData", "1");
            conn.setRequestProperty("User-Agent", "Radiotochka95TV/1.3");
            conn.setConnectTimeout(7000);
            conn.setReadTimeout(7000);
            int metaint = 0;
            String metaH = conn.getHeaderField("icy-metaint");
            if (metaH != null) {
                try { metaint = Integer.parseInt(metaH.trim()); } catch (Exception ignored) {}
            }
            if (metaint <= 0) return;

            InputStream in = conn.getInputStream();
            byte[] skipBuf = new byte[4096];
            int remaining = metaint;
            while (remaining > 0 && generation == myGen) {
                int r = in.read(skipBuf, 0, Math.min(skipBuf.length, remaining));
                if (r < 0) return;
                remaining -= r;
            }
            int metaLenByte = in.read();
            if (metaLenByte > 0) {
                int mLen = metaLenByte * 16;
                byte[] mb = new byte[mLen];
                int got = 0;
                while (got < mLen) {
                    int r = in.read(mb, got, mLen - got);
                    if (r < 0) break;
                    got += r;
                }
                String s = new String(mb, 0, got, "UTF-8");
                int idx = s.indexOf("StreamTitle='");
                if (idx >= 0) {
                    String rest = s.substring(idx + 13);
                    int end = rest.indexOf("';");
                    if (end > 0) {
                        String title = rest.substring(0, end).trim();
                        if (!title.isEmpty() && !title.equals(currentTrack)) {
                            currentTrack = title;
                            pushHistory(stName, title);
                        }
                    }
                }
            }
        } catch (Exception ignored) {
        } finally {
            if (conn != null) conn.disconnect();
        }
    }

    private static String unescape(String s) {
        return s.replace("&quot;", "\"")
                .replace("&#039;", "'")
                .replace("&amp;", "&")
                .replace("&laquo;", "«")
                .replace("&raquo;", "»")
                .trim();
    }

    private synchronized void pushHistory(String stationName, String title) {
        String ts = new SimpleDateFormat("HH:mm", Locale.US).format(new Date());
        String line = "[" + ts + "] [" + stationName + "] " + title;
        if (history.isEmpty() || !history.get(0).endsWith(title)) {
            history.add(0, line);
            if (history.size() > 30) history.remove(history.size() - 1);
        }
    }

    @SuppressWarnings("deprecation")
    private void startForegroundCompat(String stationName) {
        try {
            if (Build.VERSION.SDK_INT >= 26) {
                NotificationChannel ch = new NotificationChannel(
                        CHANNEL_ID, "Радіо-Точка 95 TV", NotificationManager.IMPORTANCE_LOW);
                NotificationManager nm = (NotificationManager) getSystemService(NOTIFICATION_SERVICE);
                if (nm != null) nm.createNotificationChannel(ch);
            }
            Intent ni = new Intent(this, TvMainActivity.class);
            PendingIntent pi = PendingIntent.getActivity(this, 0, ni,
                    Build.VERSION.SDK_INT >= 23 ? PendingIntent.FLAG_IMMUTABLE : 0);
            Notification.Builder b = Build.VERSION.SDK_INT >= 26
                    ? new Notification.Builder(this, CHANNEL_ID)
                    : new Notification.Builder(this);
            b.setSmallIcon(R.drawable.ic_launcher)
             .setContentTitle("📻 " + stationName)
             .setContentText("Радіо-Точка 95 TV")
             .setContentIntent(pi);
            startForeground(950, b.build());
        } catch (Exception ignored) {}
    }

    public boolean isPlaying() { return isPlaying; }
    public int getCurrentStationIdx() { return currentStationIdx; }
    public String getCurrentTrack() { return currentTrack; }
    public String getCurrentProgram() { return currentProgram; }
    public String getStatusText() { return statusText; }
    public synchronized ArrayList<String> getHistory() { return new ArrayList<String>(history); }
}
