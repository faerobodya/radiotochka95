package ua.suspilneretro.radiotochka95tv;

import android.app.Activity;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.ServiceConnection;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.StateListDrawable;
import android.os.Bundle;
import android.os.Handler;
import android.os.IBinder;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Calendar;
import java.util.Date;
import java.util.Locale;

public class TvMainActivity extends Activity {
    private RadioTvService svc;
    private boolean bound = false;
    private final Handler handler = new Handler();

    private SharedPreferences prefs;
    private int themeMode = 0; // 0=RadioTochka95, 1=NewYear98, 2=GeoCities97
    private String lang = "uk";
    private boolean snowOn = true;
    private boolean garlandOn = true;
    private boolean ambientMode = false;
    private long sleepDeadlineMs = 0L;

    private LinearLayout rootLayout;
    private LinearLayout leftPane;
    private LinearLayout stationListBox;
    private final ArrayList<Button> stationButtons = new ArrayList<Button>();

    private TextView txtHeaderClock;
    private TextView txtCountdown;
    private TextView txtStationNow;
    private TextView txtTrackNow;
    private TextView txtProgramNow;
    private TextView txtStatus;
    private TvVisualizerView visualizer;

    private Button btnTheme;
    private Button btnLang;
    private Button btnSleep;
    private Button btnAmbient;
    private Button btnPlayStop;
    private Button btnPrev;
    private Button btnNext;

    private final ServiceConnection conn = new ServiceConnection() {
        @Override
        public void onServiceConnected(ComponentName name, IBinder binder) {
            RadioTvService.LocalBinder lb = (RadioTvService.LocalBinder) binder;
            svc = lb.getService();
            bound = true;
            if (!svc.isPlaying()) {
                svc.playStation(prefs.getInt("station_idx", 0));
            }
            refreshUi();
        }

        @Override
        public void onServiceDisconnected(ComponentName name) {
            bound = false;
            svc = null;
        }
    };

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        prefs = getSharedPreferences("rt95_tv_prefs", MODE_PRIVATE);
        themeMode = prefs.getInt("theme", 0);
        lang = prefs.getString("lang", "uk");
        snowOn = prefs.getBoolean("snow", true);
        garlandOn = prefs.getBoolean("garland", true);

        buildTvUi();

        Intent si = new Intent(this, RadioTvService.class);
        startService(si);
        bindService(si, conn, Context.BIND_AUTO_CREATE);

        handler.post(tickRunnable);
    }

    @Override
    protected void onDestroy() {
        handler.removeCallbacks(tickRunnable);
        if (bound) {
            unbindService(conn);
            bound = false;
        }
        super.onDestroy();
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE || keyCode == KeyEvent.KEYCODE_MEDIA_PLAY) {
            togglePlayStop();
            return true;
        }
        if (keyCode == KeyEvent.KEYCODE_CHANNEL_UP || keyCode == KeyEvent.KEYCODE_MEDIA_NEXT) {
            stepStation(1);
            return true;
        }
        if (keyCode == KeyEvent.KEYCODE_CHANNEL_DOWN || keyCode == KeyEvent.KEYCODE_MEDIA_PREVIOUS) {
            stepStation(-1);
            return true;
        }
        if (keyCode == KeyEvent.KEYCODE_BACK && ambientMode) {
            ambientMode = false;
            applyAmbientState();
            return true;
        }
        return super.onKeyDown(keyCode, event);
    }

    private StateListDrawable makeTvFocusBg(int normalFill, int focusFill, int borderNormal, int borderFocus) {
        GradientDrawable normal = new GradientDrawable();
        normal.setColor(normalFill);
        normal.setStroke(dp(2), borderNormal);
        normal.setCornerRadius(dp(4));

        GradientDrawable focused = new GradientDrawable();
        focused.setColor(focusFill);
        focused.setStroke(dp(4), borderFocus);
        focused.setCornerRadius(dp(4));

        StateListDrawable sld = new StateListDrawable();
        sld.addState(new int[] { android.R.attr.state_focused }, focused);
        sld.addState(new int[] { android.R.attr.state_selected }, focused);
        sld.addState(new int[] {}, normal);
        return sld;
    }

    private Button makeTvBtn(String label, int textSizeSp) {
        Button b = new Button(this);
        b.setText(label);
        b.setAllCaps(false);
        b.setFocusable(true);
        b.setFocusableInTouchMode(false);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, textSizeSp);
        b.setTextColor(Color.WHITE);
        b.setPadding(dp(12), dp(8), dp(12), dp(8));
        b.setBackground(makeTvFocusBg(
                Color.rgb(52, 42, 34),
                Color.rgb(18, 88, 128),
                Color.rgb(135, 115, 92),
                Color.rgb(255, 200, 45)
        ));
        return b;
    }

    private int dp(int v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }

    private void buildTvUi() {
        rootLayout = new LinearLayout(this);
        rootLayout.setOrientation(LinearLayout.VERTICAL);
        rootLayout.setPadding(dp(16), dp(12), dp(16), dp(12));
        rootLayout.setBackgroundColor(Color.rgb(34, 24, 18));

        // 1. Top TV Bar (Title, Countdown, Quick D-Pad Controls)
        LinearLayout topBar = new LinearLayout(this);
        topBar.setOrientation(LinearLayout.HORIZONTAL);
        topBar.setGravity(Gravity.CENTER_VERTICAL);
        topBar.setPadding(dp(10), dp(6), dp(10), dp(6));
        topBar.setBackgroundColor(Color.rgb(66, 36, 18));

        TextView brand = new TextView(this);
        brand.setText("📺 РАДІО-ТОЧКА 95 TV");
        brand.setTextColor(Color.rgb(255, 210, 90));
        brand.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        brand.setTextSize(TypedValue.COMPLEX_UNIT_SP, 18);
        topBar.addView(brand);

        txtCountdown = new TextView(this);
        txtCountdown.setTextColor(Color.rgb(120, 255, 160));
        txtCountdown.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        txtCountdown.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14);
        txtCountdown.setPadding(dp(16), 0, dp(16), 0);
        LinearLayout.LayoutParams cdLp = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        topBar.addView(txtCountdown, cdLp);

        txtHeaderClock = new TextView(this);
        txtHeaderClock.setTextColor(Color.WHITE);
        txtHeaderClock.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        txtHeaderClock.setTextSize(TypedValue.COMPLEX_UNIT_SP, 16);
        txtHeaderClock.setPadding(0, 0, dp(12), 0);
        topBar.addView(txtHeaderClock);

        btnTheme = makeTvBtn("🎨 Скін", 13);
        btnTheme.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                themeMode = (themeMode + 1) % 3;
                prefs.edit().putInt("theme", themeMode).apply();
                applyTheme();
            }
        });
        topBar.addView(btnTheme);

        btnLang = makeTvBtn("🇺🇦 УКР", 13);
        btnLang.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                lang = "uk".equals(lang) ? "ru" : "uk";
                prefs.edit().putString("lang", lang).apply();
                refreshLabels();
            }
        });
        topBar.addView(btnLang);

        btnSleep = makeTvBtn("🌙 Сон", 13);
        btnSleep.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                if (sleepDeadlineMs == 0L) sleepDeadlineMs = System.currentTimeMillis() + 30L * 60000L;
                else if (sleepDeadlineMs - System.currentTimeMillis() < 45L * 60000L) sleepDeadlineMs = System.currentTimeMillis() + 60L * 60000L;
                else sleepDeadlineMs = 0L;
                refreshUi();
            }
        });
        topBar.addView(btnSleep);

        btnAmbient = makeTvBtn("⛶ Екран", 13);
        btnAmbient.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                ambientMode = !ambientMode;
                applyAmbientState();
            }
        });
        topBar.addView(btnAmbient);

        rootLayout.addView(topBar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        // 2. Main 2-Column 10-Foot Body
        LinearLayout body = new LinearLayout(this);
        body.setOrientation(LinearLayout.HORIZONTAL);
        body.setPadding(0, dp(10), 0, 0);

        // Left: D-Pad Focusable Station Deck
        leftPane = new LinearLayout(this);
        leftPane.setOrientation(LinearLayout.VERTICAL);
        leftPane.setPadding(0, 0, dp(12), 0);

        ScrollView scroll = new ScrollView(this);
        stationListBox = new LinearLayout(this);
        stationListBox.setOrientation(LinearLayout.VERTICAL);
        for (int i = 0; i < RadioTvService.STATIONS.length; i++) {
            final int idx = i;
            Button sb = makeTvBtn((i + 1) + ". " + RadioTvService.STATIONS[i][0] + "  [" + RadioTvService.STATIONS[i][2] + "]", 15);
            sb.setGravity(Gravity.LEFT | Gravity.CENTER_VERTICAL);
            LinearLayout.LayoutParams sblp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            sblp.bottomMargin = dp(6);
            sb.setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    if (svc != null) {
                        prefs.edit().putInt("station_idx", idx).apply();
                        svc.playStation(idx);
                        refreshUi();
                    }
                }
            });
            stationButtons.add(sb);
            stationListBox.addView(sb, sblp);
        }
        scroll.addView(stationListBox);
        leftPane.addView(scroll, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));

        body.addView(leftPane, new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.MATCH_PARENT, 0.37f));

        // Right: Giant TV VFD Now-Playing + Live Visualizer Stage + Transport
        LinearLayout rightPane = new LinearLayout(this);
        rightPane.setOrientation(LinearLayout.VERTICAL);

        LinearLayout vfdCard = new LinearLayout(this);
        vfdCard.setOrientation(LinearLayout.VERTICAL);
        vfdCard.setPadding(dp(14), dp(10), dp(14), dp(10));
        vfdCard.setBackgroundColor(Color.rgb(12, 26, 18));

        txtStationNow = new TextView(this);
        txtStationNow.setTextColor(Color.rgb(255, 200, 75));
        txtStationNow.setTextSize(TypedValue.COMPLEX_UNIT_SP, 24);
        txtStationNow.setTypeface(Typeface.DEFAULT_BOLD);
        vfdCard.addView(txtStationNow);

        txtTrackNow = new TextView(this);
        txtTrackNow.setTextColor(Color.rgb(110, 255, 165));
        txtTrackNow.setTextSize(TypedValue.COMPLEX_UNIT_SP, 19);
        txtTrackNow.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        txtTrackNow.setPadding(0, dp(4), 0, dp(2));
        vfdCard.addView(txtTrackNow);

        txtProgramNow = new TextView(this);
        txtProgramNow.setTextColor(Color.rgb(190, 235, 210));
        txtProgramNow.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14);
        vfdCard.addView(txtProgramNow);

        txtStatus = new TextView(this);
        txtStatus.setTextColor(Color.rgb(255, 160, 80));
        txtStatus.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        txtStatus.setTypeface(Typeface.MONOSPACE);
        vfdCard.addView(txtStatus);

        rightPane.addView(vfdCard, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        visualizer = new TvVisualizerView(this);
        LinearLayout.LayoutParams visLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f);
        visLp.topMargin = dp(8);
        visLp.bottomMargin = dp(8);
        rightPane.addView(visualizer, visLp);

        // Big Remote Transport Controls
        LinearLayout controls = new LinearLayout(this);
        controls.setOrientation(LinearLayout.HORIZONTAL);
        controls.setGravity(Gravity.CENTER);

        btnPrev = makeTvBtn("⏮ Попередня", 15);
        btnPrev.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) { stepStation(-1); }
        });
        controls.addView(btnPrev);

        btnPlayStop = makeTvBtn("▶ ГРАТИ", 16);
        LinearLayout.LayoutParams playLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        playLp.leftMargin = dp(10);
        playLp.rightMargin = dp(10);
        btnPlayStop.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) { togglePlayStop(); }
        });
        controls.addView(btnPlayStop, playLp);

        btnNext = makeTvBtn("⏭ Наступна", 15);
        btnNext.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) { stepStation(1); }
        });
        controls.addView(btnNext);

        rightPane.addView(controls, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        body.addView(rightPane, new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.MATCH_PARENT, 0.63f));

        rootLayout.addView(body, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        setContentView(rootLayout);
        applyTheme();
        refreshLabels();
        if (!stationButtons.isEmpty()) stationButtons.get(0).requestFocus();
    }

    private void togglePlayStop() {
        if (svc == null) return;
        if (svc.isPlaying()) svc.stopPlayback();
        else svc.playStation(svc.getCurrentStationIdx());
        refreshUi();
    }

    private void stepStation(int delta) {
        if (svc == null) return;
        int n = RadioTvService.STATIONS.length;
        int next = (svc.getCurrentStationIdx() + delta + n) % n;
        prefs.edit().putInt("station_idx", next).apply();
        svc.playStation(next);
        refreshUi();
    }

    private void applyAmbientState() {
        leftPane.setVisibility(ambientMode ? View.GONE : View.VISIBLE);
        refreshLabels();
    }

    private void applyTheme() {
        int bg = themeMode == 1 ? Color.rgb(18, 22, 34)
                : (themeMode == 2 ? Color.rgb(18, 12, 42) : Color.rgb(34, 24, 18));
        rootLayout.setBackgroundColor(bg);
        refreshLabels();
    }

    private void refreshLabels() {
        boolean ru = "ru".equals(lang);
        String themeLbl = themeMode == 0 ? (ru ? "🎨 Радио-95" : "🎨 Радіо-95")
                : (themeMode == 1 ? (ru ? "🎄 Нов.Год 98" : "🎄 Новий Рік 98") : "🌐 GeoCities 97");
        btnTheme.setText(themeLbl);
        btnLang.setText(ru ? "🇷🇺 РУС" : "🇺🇦 УКР");
        btnAmbient.setText(ambientMode ? (ru ? "🗗 Панель" : "🗗 Панель") : (ru ? "⛶ ТВ-Экран" : "⛶ ТВ-Екран"));
        btnPrev.setText(ru ? "⏮ Предыдущая" : "⏮ Попередня");
        btnNext.setText(ru ? "⏭ Следующая" : "⏭ Наступна");
    }

    private final Runnable tickRunnable = new Runnable() {
        @Override
        public void run() {
            refreshUi();
            if (sleepDeadlineMs > 0L && System.currentTimeMillis() >= sleepDeadlineMs) {
                sleepDeadlineMs = 0L;
                if (svc != null) svc.stopPlayback();
            }
            handler.postDelayed(this, 600);
        }
    };

    private void refreshUi() {
        boolean ru = "ru".equals(lang);
        txtHeaderClock.setText(new SimpleDateFormat("HH:mm:ss", Locale.US).format(new Date()));

        // Countdown to New Year
        Calendar now = Calendar.getInstance();
        int targetYear = now.get(Calendar.YEAR) + 1;
        Calendar ny = Calendar.getInstance();
        ny.set(targetYear, Calendar.JANUARY, 1, 0, 0, 0);
        long diffSec = Math.max(0L, (ny.getTimeInMillis() - now.getTimeInMillis()) / 1000L);
        long d = diffSec / 86400L;
        long h = (diffSec % 86400L) / 3600L;
        long m = (diffSec % 3600L) / 60L;
        long s = diffSec % 60L;
        txtCountdown.setText(String.format(Locale.US,
                ru ? "🎄 ДО %d: %d дн. %02d:%02d:%02d" : "🎄 ДО %d: %d дн. %02d:%02d:%02d",
                targetYear, d, h, m, s));

        if (sleepDeadlineMs > 0L) {
            long minLeft = Math.max(1L, (sleepDeadlineMs - System.currentTimeMillis()) / 60000L);
            btnSleep.setText("🌙 " + minLeft + (ru ? " м" : " хв"));
        } else {
            btnSleep.setText(ru ? "🌙 Сон" : "🌙 Сон");
        }

        if (svc == null) return;
        int cur = svc.getCurrentStationIdx();
        boolean playing = svc.isPlaying();
        txtStationNow.setText("📻 " + RadioTvService.STATIONS[cur][0] + " (" + RadioTvService.STATIONS[cur][2] + ")");
        String tr = svc.getCurrentTrack();
        if (tr.isEmpty()) {
            txtTrackNow.setText(playing ? (ru ? "♪ Прямой эфир ♪" : "♪ Прямий ефір ♪") : (ru ? "Остановлено" : "Зупинено"));
        } else {
            txtTrackNow.setText("♪ " + tr);
        }
        String prog = svc.getCurrentProgram();
        txtProgramNow.setText(prog.isEmpty() ? "" : ((ru ? "Передача: " : "Передача: ") + prog));
        txtStatus.setText("STATUS: " + svc.getStatusText());

        btnPlayStop.setText(playing ? (ru ? "⏹ СТОП" : "⏹ СТОП") : (ru ? "▶ ИГРАТЬ" : "▶ ГРАТИ"));
        visualizer.setState(playing, themeMode, snowOn, garlandOn);

        for (int i = 0; i < stationButtons.size(); i++) {
            Button b = stationButtons.get(i);
            String prefix = (i == cur) ? "▶ " : "   ";
            b.setText(prefix + (i + 1) + ". " + RadioTvService.STATIONS[i][0] + " [" + RadioTvService.STATIONS[i][2] + "]");
            b.setTextColor(i == cur ? Color.rgb(255, 220, 85) : Color.WHITE);
        }
    }
}
