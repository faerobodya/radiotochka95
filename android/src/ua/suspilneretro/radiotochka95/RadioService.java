package ua.suspilneretro.radiotochka95;

import android.app.Notification;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Intent;
import android.media.AudioManager;
import android.media.MediaPlayer;
import android.os.Binder;
import android.os.IBinder;
import android.os.PowerManager;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Date;
import java.util.Locale;

public class RadioService extends Service {
    public static final String[][] STATIONS = new String[][] {
        {"Радіоточка", "http://radio.ukr.radio:8000/ur5-mp3", "ДРТ-1 • 192K", "0"},
        {"Укр. Радіо УР-1", "http://radio.ukr.radio:8000/ur1-mp3", "УР-1 • 192K", "0"},
        {"Радіо Промінь", "http://radio.ukr.radio:8000/ur2-mp3", "УР-2 • 192K", "0"},
        {"Радіо Культура", "http://radio.ukr.radio:8000/ur3-mp3", "УР-3 • 192K", "0"},
        {"Тиса-ФМ", "http://radio.ukr.radio:8000/tysafm-mp3", "ТИСА • 192K", "0"},
        {"RUI (УР-4)", "http://radio.ukr.radio:8000/ur4-mp3", "УР-4 • 192K", "0"},
        {"Хіт ФМ", "http://online.hitfm.ua/HitFM", "96.4 FM • 128K", "0"},
        {"Radio ROKS", "http://online.radioroks.ua/RadioROKS", "103.6 FM • 128K", "0"},
        {"FaeroFM", "http://potok.faero.top/", "Retro • 192K", "0"},
        {"RFI Русский", "http://rfienrusse64k.ice.infomaniak.ch/rfienrusse-64.mp3", "Незалежне • 64K", "1"},
        {"Радио Свобода", "http://stream.radiojar.com/hcrb063nn3quv", "Незалежне • WEB", "1"}
    };

    private final IBinder binder = new LocalBinder();
    private MediaPlayer player;
    private volatile int generation = 0;
    private volatile boolean isPlaying = false;
    private volatile int currentStationIdx = 0;
    private volatile String currentTrack = "";
    private volatile String statusText = "СТОП";
    private volatile boolean isRecording = false;
    private volatile boolean armedForNext = false;
    private volatile boolean recordingNextSingle = false;
    private volatile boolean stopAfterNextSong = true;
    private volatile String armedTitle = "";
    private volatile long recordedBytes = 0;
    private FileOutputStream recStream = null;
    private final ArrayList<String> history = new ArrayList<String>();
    private final CastHelper castHelper = new CastHelper();
    private volatile String castStatus = "Відключено";

    public class LocalBinder extends Binder {
        public RadioService getService() {
            return RadioService.this;
        }
    }

    @Override
    public IBinder onBind(Intent intent) {
        return binder;
    }

    @Override
    public void onDestroy() {
        stopPlayback();
        stopRecording();
        castHelper.stopCasting();
        super.onDestroy();
    }

    public synchronized void playStation(final int idx) {
        if (idx < 0 || idx >= STATIONS.length) return;
        stopPlayback();
        currentStationIdx = idx;
        final int myGen = ++generation;
        final String stName = STATIONS[idx][0];
        final String streamUrl = STATIONS[idx][1];
        statusText = "ПІДКЛЮЧЕННЯ...";
        currentTrack = "";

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
                    statusText = "В ЕФІРІ";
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
                icyLoop(myGen, stName, streamUrl);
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

    public synchronized void toggleRecordNow() {
        if (isRecording) {
            stopRecording();
        } else {
            armedForNext = false;
            recordingNextSingle = false;
            startRecordingFile(STATIONS[currentStationIdx][0], currentTrack);
        }
    }

    public synchronized void toggleArmNext() {
        if (armedForNext) {
            armedForNext = false;
        } else {
            stopRecording();
            armedTitle = currentTrack;
            armedForNext = true;
        }
    }

    public void setStopAfterNextSong(boolean v) {
        stopAfterNextSong = v;
    }

    public boolean isStopAfterNextSong() {
        return stopAfterNextSong;
    }

    private synchronized void startRecordingFile(String stName, String track) {
        stopRecording();
        try {
            File dir = RealtoneHelper.getRecordingsDir();
            String stamp = new SimpleDateFormat("yyyy-MM-dd_HH-mm-ss", Locale.US).format(new Date());
            String base = (track == null || track.trim().length() == 0) ? stName : track.trim();
            base = base.replaceAll("[<>:\"/\\\\|?*]", "_");
            if (base.length() > 48) base = base.substring(0, 48);
            File out = new File(dir, stamp + "_" + base + ".mp3");
            recStream = new FileOutputStream(out);
            recordedBytes = 0;
            isRecording = true;
        } catch (Exception e) {
            isRecording = false;
        }
    }

    public synchronized void stopRecording() {
        isRecording = false;
        recordingNextSingle = false;
        if (recStream != null) {
            try {
                recStream.flush();
                recStream.close();
            } catch (Exception ignored) {}
            recStream = null;
        }
    }

    public void castCurrentToIp(String ip) {
        String stName = STATIONS[currentStationIdx][0];
        String streamUrl = STATIONS[currentStationIdx][1];
        castHelper.castStream(ip, streamUrl, stName, currentTrack, new CastHelper.Callback() {
            @Override
            public void onCastStatus(String msg) {
                castStatus = msg;
            }
        });
    }

    public void stopCast() {
        castHelper.stopCasting();
        castStatus = "Відключено";
    }

    private void icyLoop(int myGen, String stName, String streamUrl) {
        HttpURLConnection conn = null;
        try {
            conn = (HttpURLConnection) new URL(streamUrl).openConnection();
            conn.setRequestProperty("Icy-MetaData", "1");
            conn.setRequestProperty("User-Agent", "WinampMPEG/5.0");
            conn.setConnectTimeout(8000);
            conn.setReadTimeout(12000);
            int metaint = 0;
            String mi = conn.getHeaderField("icy-metaint");
            if (mi != null) {
                try { metaint = Integer.parseInt(mi.trim()); } catch (Exception ignored) {}
            }

            InputStream in = conn.getInputStream();
            byte[] buf = new byte[4096];
            int audioLeft = metaint;

            while (generation == myGen) {
                if (metaint <= 0) {
                    int n = in.read(buf);
                    if (n <= 0) break;
                    writeRec(buf, n);
                } else if (audioLeft > 0) {
                    int want = Math.min(audioLeft, buf.length);
                    int n = in.read(buf, 0, want);
                    if (n <= 0) break;
                    audioLeft -= n;
                    writeRec(buf, n);
                } else {
                    int lenByte = in.read();
                    if (lenByte < 0) break;
                    int metaLen = lenByte * 16;
                    if (metaLen > 0) {
                        byte[] mb = new byte[metaLen];
                        int got = 0;
                        while (got < metaLen) {
                            int r = in.read(mb, got, metaLen - got);
                            if (r <= 0) break;
                            got += r;
                        }
                        String metaStr = new String(mb, 0, got, "UTF-8");
                        String title = parseStreamTitle(metaStr);
                        if (title != null && title.length() > 0 && !title.equals(currentTrack)) {
                            currentTrack = title;
                            synchronized (history) {
                                String tStamp = new SimpleDateFormat("HH:mm", Locale.US).format(new Date());
                                history.add(0, "[" + tStamp + "] " + stName + ": " + title);
                                if (history.size() > 50) history.remove(history.size() - 1);
                            }
                            if (recordingNextSingle && stopAfterNextSong) {
                                stopRecording();
                            } else if (armedForNext && !title.equals(armedTitle)) {
                                armedForNext = false;
                                recordingNextSingle = true;
                                startRecordingFile(stName, title);
                            }
                        }
                    }
                    audioLeft = metaint;
                }
            }
        } catch (Exception ignored) {
        } finally {
            if (conn != null) conn.disconnect();
        }
    }

    private synchronized void writeRec(byte[] buf, int n) {
        if (isRecording && recStream != null) {
            try {
                recStream.write(buf, 0, n);
                recordedBytes += n;
            } catch (Exception ignored) {
                stopRecording();
            }
        }
    }

    private String parseStreamTitle(String raw) {
        String key = "StreamTitle='";
        int s = raw.indexOf(key);
        if (s < 0) return null;
        s += key.length();
        int e = raw.indexOf("';", s);
        if (e < 0) e = raw.indexOf('\'', s);
        if (e < 0) return null;
        return raw.substring(s, e).trim();
    }

    @SuppressWarnings("deprecation")
    private void startForegroundCompat(String stationName) {
        Intent i = new Intent(this, MainActivity.class);
        PendingIntent pi = PendingIntent.getActivity(this, 0, i, 0);
        Notification n = new Notification(R.drawable.ic_launcher, "Радіо-Точка 95: " + stationName, System.currentTimeMillis());
        try {
            Notification.class.getMethod("setLatestEventInfo", android.content.Context.class, CharSequence.class, CharSequence.class, PendingIntent.class)
                .invoke(n, this, "Радіо-Точка 95", stationName, pi);
        } catch (Exception ignored) {}
        startForeground(101, n);
    }

    public boolean isPlaying() { return isPlaying; }
    public int getCurrentStationIdx() { return currentStationIdx; }
    public String getCurrentTrack() { return currentTrack; }
    public String getStatusText() { return statusText; }
    public boolean isRecording() { return isRecording; }
    public boolean isArmedForNext() { return armedForNext; }
    public long getRecordedBytes() { return recordedBytes; }
    public String getCastStatus() { return castStatus; }
    public ArrayList<String> getHistory() {
        synchronized (history) {
            return new ArrayList<String>(history);
        }
    }
}
