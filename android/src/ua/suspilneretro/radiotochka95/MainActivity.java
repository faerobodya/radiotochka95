package ua.suspilneretro.radiotochka95;

import android.app.Activity;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.ServiceConnection;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.os.Handler;
import android.os.IBinder;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import java.io.File;
import java.util.ArrayList;
import java.util.Calendar;

public class MainActivity extends Activity {
    private RadioService service;
    private boolean bound = false;
    private boolean isRu = false;
    private int themeMode = 0; // 0 = RadioTochka95, 1 = NewYear98, 2 = GeoCities97
    private boolean showGarland = true;
    private boolean showSnow = true;
    private boolean showCountdown = true;
    private boolean showRuIndependent = false;
    private int activeTab = 0; // 0 = Stations/History, 1 = Realtone Phone, 2 = TV Cast (Android 10+), 3 = Settings
    private long sleepUntilMs = 0;
    private long phoneRingUntilMs = 0;
    private String toastMsg = "";
    private int selectedRecIdx = 0;

    private final Handler handler = new Handler();
    private LinearLayout rootLayout;
    private LinearLayout titleBar;
    private TextView titleTxt;
    private RetroDeckView deckView;
    private TextView lcdMain;
    private TextView lcdSub;
    private TextView countdownView;
    private TextView toastView;
    private Button btnLang;
    private Button btnPlayStop;
    private Button btnRecNow;
    private Button btnRecNext;
    private final Button[] tabBtns = new Button[4];
    private final LinearLayout[] tabPanels = new LinearLayout[4];

    private final ArrayList<Button> stationBtns = new ArrayList<Button>();
    private TextView historyView;
    private TextView phoneInfoView;
    private EditText castIpInput;
    private TextView castStatusView;
    private TextView sleepInfoView;
    private Button[] themeBtns = new Button[3];
    private Button btnToggleGarland, btnToggleSnow, btnToggleCountdown, btnToggleRuInd, btnToggleAutoStop;

    private final ServiceConnection conn = new ServiceConnection() {
        @Override
        public void onServiceConnected(ComponentName name, IBinder binder) {
            service = ((RadioService.LocalBinder) binder).getService();
            bound = true;
            if (!service.isPlaying()) {
                service.playStation(0);
            }
            refreshUi();
        }

        @Override
        public void onServiceDisconnected(ComponentName name) {
            bound = false;
            service = null;
        }
    };

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        rootLayout = new LinearLayout(this);
        rootLayout.setOrientation(LinearLayout.VERTICAL);
        rootLayout.setPadding(8, 8, 8, 8);

        // Title bar
        titleBar = new LinearLayout(this);
        titleBar.setOrientation(LinearLayout.HORIZONTAL);
        titleBar.setPadding(10, 6, 10, 6);
        titleBar.setGravity(Gravity.CENTER_VERTICAL);

        titleTxt = new TextView(this);
        titleTxt.setTypeface(Typeface.DEFAULT_BOLD);
        titleTxt.setTextSize(12.5f);
        titleBar.addView(titleTxt, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));

        btnLang = makeRetroBtn("УКР", false);
        btnLang.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                isRu = !isRu;
                if (isRu) showRuIndependent = true;
                refreshUi();
            }
        });
        titleBar.addView(btnLang);
        rootLayout.addView(titleBar);

        // Retro animated speaker + garland + snow + Nokia phone mini animation canvas
        deckView = new RetroDeckView(this);
        rootLayout.addView(deckView, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 134));

        // New Year Countdown
        countdownView = new TextView(this);
        countdownView.setBackgroundColor(Color.rgb(10, 24, 14));
        countdownView.setTextColor(Color.rgb(255, 190, 40));
        countdownView.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        countdownView.setTextSize(11.5f);
        countdownView.setGravity(Gravity.CENTER);
        countdownView.setPadding(6, 4, 6, 4);
        rootLayout.addView(countdownView);

        // VFD LCD Display
        LinearLayout lcdBox = new LinearLayout(this);
        lcdBox.setOrientation(LinearLayout.VERTICAL);
        lcdBox.setBackgroundColor(Color.rgb(8, 22, 12));
        lcdBox.setPadding(10, 7, 10, 7);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        lp.setMargins(0, 4, 0, 4);
        lcdMain = new TextView(this);
        lcdMain.setTextColor(Color.rgb(65, 255, 95));
        lcdMain.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        lcdMain.setTextSize(14.5f);
        lcdBox.addView(lcdMain);
        lcdSub = new TextView(this);
        lcdSub.setTextColor(Color.rgb(255, 190, 40));
        lcdSub.setTypeface(Typeface.MONOSPACE);
        lcdSub.setTextSize(11f);
        lcdBox.addView(lcdSub);
        rootLayout.addView(lcdBox, lp);

        // Transport & Recording Row
        LinearLayout ctrlRow = new LinearLayout(this);
        ctrlRow.setOrientation(LinearLayout.HORIZONTAL);
        btnPlayStop = makeRetroBtn("■ СТОП", false);
        btnPlayStop.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                if (service == null) return;
                if (service.isPlaying()) service.stopPlayback();
                else service.playStation(service.getCurrentStationIdx());
                refreshUi();
            }
        });
        btnRecNow = makeRetroBtn("● ЗАПИС", false);
        btnRecNow.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                if (service != null) service.toggleRecordNow();
                refreshUi();
            }
        });
        btnRecNext = makeRetroBtn("⏭ НАСТУПНА", false);
        btnRecNext.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                if (service != null) service.toggleArmNext();
                refreshUi();
            }
        });
        ctrlRow.addView(btnPlayStop, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        ctrlRow.addView(btnRecNow, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        ctrlRow.addView(btnRecNext, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1.2f));
        rootLayout.addView(ctrlRow);

        toastView = new TextView(this);
        toastView.setTextSize(11.5f);
        toastView.setPadding(4, 3, 4, 3);
        toastView.setVisibility(View.GONE);
        rootLayout.addView(toastView);

        // 4 Folder Tabs: Stations | Realtone Phone | TV Cast (10+) | Settings
        LinearLayout tabRow = new LinearLayout(this);
        tabRow.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams trp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        trp.setMargins(0, 6, 0, 4);
        String[] tabTitles = {"📻 Станції", "📱 Ріалтон", "📺 ТБ Cast", "⚙ Налашт."};
        for (int i = 0; i < 4; i++) {
            final int ti = i;
            tabBtns[i] = makeRetroBtn(tabTitles[i], i == 0);
            tabBtns[i].setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    activeTab = ti;
                    refreshUi();
                }
            });
            tabRow.addView(tabBtns[i], new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        }
        rootLayout.addView(tabRow, trp);

        // Scrollable Tab Content Area
        ScrollView scroll = new ScrollView(this);
        LinearLayout contentHost = new LinearLayout(this);
        contentHost.setOrientation(LinearLayout.VERTICAL);

        buildTabStations(contentHost);
        buildTabPhone(contentHost);
        buildTabCast(contentHost);
        buildTabSettings(contentHost);

        scroll.addView(contentHost);
        rootLayout.addView(scroll, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f));

        setContentView(rootLayout);

        Intent svcIntent = new Intent(this, RadioService.class);
        startService(svcIntent);
        bindService(svcIntent, conn, Context.BIND_AUTO_CREATE);
        handler.post(uiTicker);
    }

    private void buildTabStations(LinearLayout parent) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        for (int i = 0; i < RadioService.STATIONS.length; i++) {
            final int idx = i;
            Button sb = makeRetroBtn("[" + (i + 1) + "] " + RadioService.STATIONS[i][0] + " (" + RadioService.STATIONS[i][2] + ")", i == 0);
            sb.setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    if (service != null) service.playStation(idx);
                    refreshUi();
                }
            });
            LinearLayout.LayoutParams sp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
            sp.setMargins(0, 3, 0, 3);
            box.addView(sb, sp);
            stationBtns.add(sb);
        }
        historyView = new TextView(this);
        historyView.setTypeface(Typeface.MONOSPACE);
        historyView.setTextSize(11f);
        historyView.setPadding(8, 8, 8, 8);
        LinearLayout.LayoutParams hp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        hp.setMargins(0, 8, 0, 4);
        box.addView(historyView, hp);
        tabPanels[0] = box;
        parent.addView(box);
    }

    private void buildTabPhone(LinearLayout parent) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        phoneInfoView = new TextView(this);
        phoneInfoView.setTextSize(12f);
        phoneInfoView.setPadding(4, 4, 4, 6);
        box.addView(phoneInfoView);

        Button btnNextRec = makeRetroBtn("⏭ Записати наступну пісню (цілком)", false);
        btnNextRec.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                if (service != null) {
                    service.setStopAfterNextSong(true);
                    service.toggleArmNext();
                }
                refreshUi();
            }
        });
        box.addView(btnNextRec);

        Button btnPrevRec = makeRetroBtn("⬆ Вибрати інший запис", false);
        btnPrevRec.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                ArrayList<File> list = RealtoneHelper.listMp3Recordings();
                if (!list.isEmpty()) selectedRecIdx = (selectedRecIdx + 1) % list.size();
                refreshUi();
            }
        });
        box.addView(btnPrevRec);

        Button btnCut = makeRetroBtn("🎵 Зробити ріалтон MP3 (15–40 сек)", false);
        btnCut.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                ArrayList<File> list = RealtoneHelper.listMp3Recordings();
                if (list.isEmpty()) {
                    setToast(isRu ? "Сначала запишите песню!" : "Спочатку запишіть пісню!");
                    return;
                }
                File src = list.get(selectedRecIdx % list.size());
                try {
                    File dst = RealtoneHelper.sliceMp3Realtone(src, 15f, 25f);
                    phoneRingUntilMs = System.currentTimeMillis() + 4000;
                    setToast((isRu ? "Реалтон готов: " : "Ріалтон готовий: ") + dst.getName());
                } catch (Exception e) {
                    setToast(e.getMessage());
                }
            }
        });
        box.addView(btnCut);

        tabPanels[1] = box;
        parent.addView(box);
    }

    private void buildTabCast(LinearLayout parent) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);

        TextView info = new TextView(this);
        info.setTextSize(12.5f);
        info.setPadding(4, 4, 4, 8);
        if (!CastHelper.isSupportedOnDevice()) {
            info.setText("📺 Трансляція на телевізор (Chromecast / Mi Box) працює лише на Android 10 і новіше (поточний пристрій: Android API " + android.os.Build.VERSION.SDK_INT + ").");
            box.addView(info);
        } else {
            info.setText("📺 Трансляція на телевізор / Xiaomi Mi Box (Chromecast, порт 8009). Введіть IP приставки/ТБ:");
            box.addView(info);

            castIpInput = new EditText(this);
            castIpInput.setHint("192.168.1.105");
            castIpInput.setSingleLine(true);
            box.addView(castIpInput);

            LinearLayout row = new LinearLayout(this);
            row.setOrientation(LinearLayout.HORIZONTAL);
            Button btnCast = makeRetroBtn("▶ Транслювати на ТБ", false);
            btnCast.setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    String ip = castIpInput.getText().toString().trim();
                    if (service != null && ip.length() > 0) service.castCurrentToIp(ip);
                    refreshUi();
                }
            });
            Button btnStopCast = makeRetroBtn("■ Стоп ТБ", false);
            btnStopCast.setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    if (service != null) service.stopCast();
                    refreshUi();
                }
            });
            row.addView(btnCast, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
            row.addView(btnStopCast, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
            box.addView(row);

            castStatusView = new TextView(this);
            castStatusView.setPadding(4, 8, 4, 4);
            box.addView(castStatusView);
        }

        tabPanels[2] = box;
        parent.addView(box);
    }

    private void buildTabSettings(LinearLayout parent) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);

        TextView themeHdr = new TextView(this);
        themeHdr.setText("🎨 Стиль оформлення:");
        themeHdr.setTypeface(Typeface.DEFAULT_BOLD);
        box.addView(themeHdr);

        String[] tNames = {"Радіо-Точка 95", "Новорічна 98", "GeoCities 97"};
        LinearLayout tRow = new LinearLayout(this);
        tRow.setOrientation(LinearLayout.HORIZONTAL);
        for (int i = 0; i < 3; i++) {
            final int ti = i;
            themeBtns[i] = makeRetroBtn(tNames[i], i == 0);
            themeBtns[i].setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    themeMode = ti;
                    if (ti == 1) { showGarland = true; showSnow = true; }
                    refreshUi();
                }
            });
            tRow.addView(themeBtns[i], new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        }
        box.addView(tRow);

        btnToggleGarland = makeRetroBtn("🎄 Гірлянда", true);
        btnToggleGarland.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) { showGarland = !showGarland; refreshUi(); }
        });
        btnToggleSnow = makeRetroBtn("❄ Сніг", true);
        btnToggleSnow.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) { showSnow = !showSnow; refreshUi(); }
        });
        btnToggleCountdown = makeRetroBtn("⏳ Відлік до Нового року", true);
        btnToggleCountdown.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) {
                showCountdown = !showCountdown;
                countdownView.setVisibility(showCountdown ? View.VISIBLE : View.GONE);
                refreshUi();
            }
        });
        btnToggleRuInd = makeRetroBtn("🕊 Незалежні RU (RFI/Свобода)", false);
        btnToggleRuInd.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) { showRuIndependent = !showRuIndependent; refreshUi(); }
        });
        btnToggleAutoStop = makeRetroBtn("⏹ Автостоп після пісні", true);
        btnToggleAutoStop.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) {
                if (service != null) service.setStopAfterNextSong(!service.isStopAfterNextSong());
                refreshUi();
            }
        });

        for (Button b : new Button[] {btnToggleGarland, btnToggleSnow, btnToggleCountdown, btnToggleRuInd, btnToggleAutoStop}) {
            LinearLayout.LayoutParams bp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
            bp.setMargins(0, 3, 0, 3);
            box.addView(b, bp);
        }

        // Sleep Timer
        LinearLayout sRow = new LinearLayout(this);
        sRow.setOrientation(LinearLayout.HORIZONTAL);
        for (final int mins : new int[] {15, 30, 60}) {
            Button sb = makeRetroBtn("⏱ " + mins + " хв", false);
            sb.setOnClickListener(new View.OnClickListener() {
                @Override public void onClick(View v) {
                    sleepUntilMs = System.currentTimeMillis() + mins * 60_000L;
                    refreshUi();
                }
            });
            sRow.addView(sb, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        }
        box.addView(sRow);

        sleepInfoView = new TextView(this);
        sleepInfoView.setPadding(4, 6, 4, 4);
        box.addView(sleepInfoView);

        tabPanels[3] = box;
        parent.addView(box);
    }

    private void setToast(String m) {
        toastMsg = m;
        toastView.setText("💬 " + m);
        toastView.setVisibility(View.VISIBLE);
    }

    private final Runnable uiTicker = new Runnable() {
        @Override
        public void run() {
            if (sleepUntilMs > 0 && System.currentTimeMillis() >= sleepUntilMs) {
                sleepUntilMs = 0;
                if (service != null) { service.stopPlayback(); service.stopRecording(); }
                setToast(isRu ? "Таймер сна сработал" : "Таймер сну спрацював");
            }
            refreshUi();
            deckView.invalidate();
            handler.postDelayed(this, 220);
        }
    };

    @Override
    protected void onDestroy() {
        handler.removeCallbacks(uiTicker);
        if (bound) {
            unbindService(conn);
            bound = false;
        }
        super.onDestroy();
    }

    private Button makeRetroBtn(String text, boolean active) {
        Button b = new Button(this);
        b.setText(text);
        b.setTextSize(11f);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        styleRetroBtn(b, active);
        return b;
    }

    private void styleRetroBtn(Button b, boolean active) {
        int bgActive = (themeMode == 1) ? Color.rgb(140, 18, 36) : ((themeMode == 2) ? Color.rgb(0, 0, 128) : Color.rgb(92, 52, 28));
        int bgIdle = (themeMode == 1) ? Color.rgb(28, 40, 74) : ((themeMode == 2) ? Color.rgb(192, 192, 192) : Color.rgb(228, 218, 194));
        int fgActive = Color.rgb(255, 244, 190);
        int fgIdle = (themeMode == 1) ? Color.rgb(235, 244, 255) : Color.rgb(24, 18, 12);

        GradientDrawable gd = new GradientDrawable();
        gd.setColor(active ? bgActive : bgIdle);
        gd.setStroke(2, active ? Color.rgb(255, 220, 120) : Color.rgb(96, 78, 58));
        b.setBackgroundDrawable(gd);
        b.setTextColor(active ? fgActive : fgIdle);
        b.setPadding(6, 5, 6, 5);
    }

    private void refreshUi() {
        int bgRoot = (themeMode == 1) ? Color.rgb(16, 24, 48) : ((themeMode == 2) ? Color.rgb(192, 192, 192) : Color.rgb(218, 206, 178));
        int bgBar = (themeMode == 1) ? Color.rgb(140, 18, 36) : ((themeMode == 2) ? Color.rgb(0, 0, 128) : Color.rgb(92, 52, 28));
        int fgText = (themeMode == 1) ? Color.rgb(235, 244, 255) : Color.rgb(28, 20, 14);
        rootLayout.setBackgroundColor(bgRoot);
        titleBar.setBackgroundColor(bgBar);
        titleTxt.setText(isRu ? "📻 РАДИО-ТОЧКА 95 v1.2 (ANDROID)" : "📻 РАДІО-ТОЧКА 95 v1.2 (ANDROID)");
        titleTxt.setTextColor(Color.rgb(255, 240, 195));

        btnLang.setText(isRu ? "РУС" : "УКР");
        styleRetroBtn(btnLang, false);

        for (int i = 0; i < 4; i++) {
            tabPanels[i].setVisibility(i == activeTab ? View.VISIBLE : View.GONE);
            styleRetroBtn(tabBtns[i], i == activeTab);
        }
        String[] tLbls = isRu
            ? new String[]{"📻 Станции", "📱 Реалтон", "📺 ТВ Cast", "⚙ Настр."}
            : new String[]{"📻 Станції", "📱 Ріалтон", "📺 ТБ Cast", "⚙ Налашт."};
        for (int i = 0; i < 4; i++) tabBtns[i].setText(tLbls[i]);

        for (int i = 0; i < 3; i++) styleRetroBtn(themeBtns[i], i == themeMode);
        styleRetroBtn(btnToggleGarland, showGarland);
        styleRetroBtn(btnToggleSnow, showSnow);
        styleRetroBtn(btnToggleCountdown, showCountdown);
        styleRetroBtn(btnToggleRuInd, showRuIndependent);
        if (service != null) styleRetroBtn(btnToggleAutoStop, service.isStopAfterNextSong());

        Calendar now = Calendar.getInstance();
        int targetYear = now.get(Calendar.YEAR) + 1;
        Calendar ny = Calendar.getInstance();
        ny.set(targetYear, Calendar.JANUARY, 1, 0, 0, 0);
        long diffSec = Math.max(0, (ny.getTimeInMillis() - now.getTimeInMillis()) / 1000L);
        countdownView.setText((isRu ? "🎄 ДО НОВОГО " : "🎄 ДО НОВОГО ") + targetYear + (isRu ? " ГОДА: " : " РОКУ: ") +
                (diffSec / 86400) + " дн. " + String.format("%02d:%02d:%02d", (diffSec % 86400) / 3600, (diffSec % 3600) / 60, diffSec % 60));

        if (sleepUntilMs > 0) {
            long left = Math.max(0, (sleepUntilMs - System.currentTimeMillis()) / 1000);
            sleepInfoView.setText((isRu ? "Таймер сна: " : "Таймер сну: ") + (left / 60) + " хв " + (left % 60) + " сек");
            sleepInfoView.setTextColor(fgText);
        } else {
            sleepInfoView.setText("");
        }

        // Update phone tab file list
        ArrayList<File> recs = RealtoneHelper.listMp3Recordings();
        if (recs.isEmpty()) {
            phoneInfoView.setText(isRu ? "Записей пока нет — запишите песню!" : "Записів ще немає — запишіть пісню!");
        } else {
            File cur = recs.get(selectedRecIdx % recs.size());
            phoneInfoView.setText((isRu ? "Выбрано (" + recs.size() + "): " : "Обрано (" + recs.size() + "): ") + cur.getName());
        }
        phoneInfoView.setTextColor(fgText);

        if (castStatusView != null && service != null) {
            castStatusView.setText(service.getCastStatus());
            castStatusView.setTextColor(fgText);
        }

        if (service == null) return;
        int idx = service.getCurrentStationIdx();
        String stName = RadioService.STATIONS[idx][0];
        String track = service.getCurrentTrack();
        lcdMain.setText(track.length() > 0 ? track : stName);
        String recInfo = service.isRecording()
            ? (" | ● REC " + (service.getRecordedBytes() / 1024) + " KB")
            : (service.isArmedForNext() ? (isRu ? " | ⏭ ЖДУ СЛЕД." : " | ⏭ ЧЕКАЮ") : "");
        lcdSub.setText(stName + " • " + service.getStatusText() + recInfo);

        btnPlayStop.setText(service.isPlaying() ? "■ СТОП" : (isRu ? "▶ ИГРАТЬ" : "▶ ГРАТИ"));
        styleRetroBtn(btnPlayStop, service.isPlaying());
        btnRecNow.setText(service.isRecording() ? (isRu ? "⏹ СТОП REC" : "⏹ СТОП ЗАП.") : (isRu ? "● ЗАПИСЬ" : "● ЗАПИС"));
        styleRetroBtn(btnRecNow, service.isRecording());
        btnRecNext.setText(service.isArmedForNext() ? (isRu ? "⏳ ЖДУ..." : "⏳ ЧЕКАЮ...") : (isRu ? "⏭ СЛЕД." : "⏭ НАСТУПНА"));
        styleRetroBtn(btnRecNext, service.isArmedForNext());

        for (int i = 0; i < stationBtns.size(); i++) {
            boolean isRuStation = "1".equals(RadioService.STATIONS[i][3]);
            stationBtns.get(i).setVisibility((!isRuStation || showRuIndependent) ? View.VISIBLE : View.GONE);
            styleRetroBtn(stationBtns.get(i), i == idx);
        }

        ArrayList<String> hist = service.getHistory();
        StringBuilder sb = new StringBuilder();
        sb.append(isRu ? "История эфира:\n" : "Історія ефіру:\n");
        if (hist.isEmpty()) sb.append(isRu ? "(появится при смене трека)" : "(з'явиться при зміні треку)");
        else for (int i = 0; i < Math.min(hist.size(), 10); i++) sb.append(hist.get(i)).append("\n");
        historyView.setText(sb.toString());
        historyView.setBackgroundColor((themeMode == 1) ? Color.rgb(22, 32, 60) : Color.rgb(235, 226, 204));
        historyView.setTextColor(fgText);
    }

    private class RetroDeckView extends View {
        private final Paint p = new Paint();
        private final int[] bulbCols = new int[] {
            Color.rgb(255, 45, 55), Color.rgb(255, 220, 35), Color.rgb(45, 255, 110),
            Color.rgb(35, 215, 255), Color.rgb(255, 65, 235)
        };

        public RetroDeckView(Context ctx) { super(ctx); }

        @Override
        protected void onDraw(Canvas c) {
            int w = getWidth();
            int h = getHeight();
            long tick = System.currentTimeMillis() / 200;

            int bg = (themeMode == 1) ? Color.rgb(16, 24, 48) : ((themeMode == 2) ? Color.rgb(0, 128, 128) : Color.rgb(218, 206, 178));
            p.setColor(bg);
            c.drawRect(0, 0, w, h, p);

            // Speaker grille
            p.setColor(Color.rgb(66, 48, 34));
            c.drawRect(8, 34, 134, h - 8, p);
            p.setColor(Color.rgb(20, 12, 8));
            for (int y = 44; y < h - 14; y += 10) {
                for (int x = 18; x < 126; x += 10) c.drawCircle(x, y, 2.3f, p);
            }

            // Neon LED + Animated Mini Pixel Nokia Phone when ringing!
            boolean playing = service != null && service.isPlaying();
            p.setColor(playing ? Color.rgb(255, 65, 25) : Color.rgb(90, 25, 15));
            c.drawCircle(154, 52, 8, p);

            boolean ringing = System.currentTimeMillis() < phoneRingUntilMs;
            int pxShake = ringing ? (int) (Math.sin(System.currentTimeMillis() * 0.04) * 3) : 0;
            p.setColor(Color.rgb(44, 56, 86));
            c.drawRect(142 + pxShake, 70, 168 + pxShake, h - 10, p);
            p.setColor(Color.rgb(139, 172, 15));
            c.drawRect(146 + pxShake, 75, 164 + pxShake, 92, p);

            // Equalizer bars
            int eqX = 184;
            int eqW = w - eqX - 10;
            p.setColor(Color.rgb(10, 24, 14));
            c.drawRect(eqX, 34, w - 10, h - 8, p);
            int bars = 12;
            int bw = Math.max(4, (eqW - 12) / bars);
            for (int i = 0; i < bars; i++) {
                int bh = playing ? (int) (10 + ((Math.sin(tick * 0.7 + i * 1.1) + 1.0) * 0.5) * (h - 56)) : 4;
                p.setColor(bh > (h - 62) ? Color.rgb(255, 60, 40) : Color.rgb(65, 255, 95));
                c.drawRect(eqX + 6 + i * bw, h - 12 - bh, eqX + 6 + i * bw + bw - 4, h - 12, p);
            }

            // Neon Christmas Garland
            if (showGarland) {
                p.setColor(Color.rgb(22, 92, 38));
                p.setStrokeWidth(3f);
                c.drawLine(0, 10, w, 10, p);
                for (int i = 0, x = 16; x < w - 12; i++, x += 28) {
                    int base = bulbCols[i % bulbCols.length];
                    boolean lit = ((i + tick) % 2) == 0;
                    p.setColor(lit ? base : Color.argb(90, Color.red(base), Color.green(base), Color.blue(base)));
                    c.drawCircle(x, 18, 6.5f, p);
                }
            }

            // Pixel Snowfall
            if (showSnow) {
                p.setColor(Color.argb(190, 235, 248, 255));
                for (int i = 0; i < 18; i++) {
                    int sx = (int) ((i * 73 + tick * 3) % Math.max(1, w));
                    int sy = (int) ((i * 29 + tick * (4 + (i % 3))) % Math.max(1, h));
                    c.drawRect(sx, sy, sx + 3, sy + 3, p);
                }
            }
        }
    }
}
