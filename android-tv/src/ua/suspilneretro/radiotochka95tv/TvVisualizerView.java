package ua.suspilneretro.radiotochka95tv;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Path;
import android.view.View;

public class TvVisualizerView extends View {
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final float[] bars = new float[24];
    private final float[] peaks = new float[24];
    private final float[] snowX = new float[40];
    private final float[] snowY = new float[40];
    private final Path scopePath = new Path();

    private boolean activeAudio = false;
    private boolean showSnow = true;
    private boolean showGarland = true;
    private int themeMode = 0; // 0=RadioTochka95, 1=NewYear98, 2=GeoCities97
    private double t = 0.0;

    public TvVisualizerView(Context ctx) {
        super(ctx);
        for (int i = 0; i < snowX.length; i++) {
            snowX[i] = (float) ((i * 73) % 100) / 100f;
            snowY[i] = (float) ((i * 37) % 100) / 100f;
        }
    }

    public void setState(boolean active, int theme, boolean snow, boolean garland) {
        this.activeAudio = active;
        this.themeMode = theme;
        this.showSnow = snow;
        this.showGarland = garland;
        postInvalidate();
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        int w = getWidth();
        int h = getHeight();
        if (w <= 0 || h <= 0) return;

        t += 0.055;

        // Background CRT
        int bgCol = themeMode == 2 ? Color.rgb(16, 12, 36) : Color.rgb(10, 22, 16);
        int gridCol = themeMode == 2 ? Color.argb(40, 140, 90, 255) : Color.argb(35, 70, 210, 120);
        int fgCol = themeMode == 2 ? Color.rgb(80, 240, 255) : Color.rgb(85, 255, 145);
        int warmCol = Color.rgb(255, 195, 60);

        canvas.drawColor(bgCol);

        // Grid
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(1.5f);
        paint.setColor(gridCol);
        for (int c = 1; c < 12; c++) {
            float gx = w * (c / 12f);
            canvas.drawLine(gx, 0, gx, h, paint);
        }
        for (int r = 1; r < 6; r++) {
            float gy = h * (r / 6f);
            canvas.drawLine(0, gy, w, gy, paint);
        }

        // Garland along top
        if (showGarland) {
            paint.setStyle(Paint.Style.FILL);
            int[] bulbs = {
                Color.rgb(255, 65, 65),
                Color.rgb(70, 255, 100),
                Color.rgb(255, 215, 50),
                Color.rgb(70, 200, 255),
                Color.rgb(255, 90, 220)
            };
            int nBulbs = 18;
            for (int i = 0; i < nBulbs; i++) {
                float bx = (w / (float) (nBulbs + 1)) * (i + 1);
                boolean lit = ((int) (t * 4) + i) % 3 != 0;
                int bc = bulbs[i % bulbs.length];
                paint.setColor(lit ? bc : Color.argb(90, Color.red(bc), Color.green(bc), Color.blue(bc)));
                canvas.drawCircle(bx, 14f, lit ? 7f : 5f, paint);
            }
        }

        // Animate 24-band Spectrum Analyzer + Falling Peaks
        float specTop = h * 0.14f;
        float specBot = h * 0.62f;
        float specH = Math.max(20f, specBot - specTop);
        float bw = w / 24f;
        paint.setStyle(Paint.Style.FILL);

        for (int i = 0; i < 24; i++) {
            float target = activeAudio
                    ? (float) (0.28 + 0.35 * Math.abs(Math.sin(t * 2.1 + i * 0.43))
                    + 0.32 * Math.abs(Math.cos(t * 3.4 - i * 0.27)))
                    : 0.04f;
            if (!activeAudio) target = 0.03f;
            bars[i] = bars[i] * 0.65f + target * 0.35f;
            if (bars[i] > peaks[i]) peaks[i] = bars[i];
            else peaks[i] = Math.max(0f, peaks[i] - 0.014f);

            float bh = bars[i] * specH;
            float x0 = i * bw + 4f;
            float barW = Math.max(4f, bw - 8f);
            int segs = (int) (bh / 8f);
            for (int s = 0; s < segs; s++) {
                float sy = specBot - (s + 1) * 8f;
                float frac = (specBot - sy) / specH;
                paint.setColor(frac > 0.78f ? Color.rgb(255, 70, 50) : (frac > 0.46f ? warmCol : fgCol));
                canvas.drawRect(x0, sy, x0 + barW, sy + 5.5f, paint);
            }
            float py = specBot - peaks[i] * specH;
            paint.setColor(Color.WHITE);
            canvas.drawRect(x0, Math.max(specTop, py - 3f), x0 + barW, Math.max(specTop, py), paint);
        }

        // CRT Oscilloscope waveform in lower third
        float scTop = h * 0.67f;
        float scBot = h * 0.94f;
        float midY = (scTop + scBot) * 0.5f;
        float amp = (scBot - scTop) * 0.42f;
        scopePath.reset();
        for (int i = 0; i <= 64; i++) {
            float x = (i / 64f) * w;
            float v = activeAudio
                    ? (float) (Math.sin(t * 5.0 + i * 0.32) * 0.55 + Math.sin(t * 11.0 - i * 0.6) * 0.35)
                    : 0f;
            float y = midY - v * amp;
            if (i == 0) scopePath.moveTo(x, y);
            else scopePath.lineTo(x, y);
        }
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(4f);
        paint.setColor(fgCol);
        canvas.drawPath(scopePath, paint);

        // Snow overlay
        if (showSnow || themeMode == 1) {
            paint.setStyle(Paint.Style.FILL);
            paint.setColor(Color.argb(185, 255, 255, 255));
            for (int i = 0; i < snowX.length; i++) {
                snowY[i] = (snowY[i] + 0.008f + (i % 3) * 0.003f) % 1.0f;
                float sx = (snowX[i] * w + (float) Math.sin(t + i) * 6f);
                float sy = snowY[i] * h;
                float sz = 2.5f + (i % 3);
                canvas.drawRect(sx, sy, sx + sz, sy + sz, paint);
            }
        }

        // Outer border
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(3f);
        paint.setColor(Color.rgb(95, 165, 115));
        canvas.drawRect(1.5f, 1.5f, w - 1.5f, h - 1.5f, paint);

        postInvalidateDelayed(33);
    }
}
