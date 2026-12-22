package ua.suspilneretro.radiotochka95;

import android.os.Environment;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;

public class RealtoneHelper {
    public static File getRecordingsDir() {
        File dir = new File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_MUSIC), "Radiotochka95");
        if (!dir.exists()) dir.mkdirs();
        return dir;
    }

    public static File getRealtonesDir() {
        File dir = new File(getRecordingsDir(), "Realtones");
        if (!dir.exists()) dir.mkdirs();
        return dir;
    }

    public static ArrayList<File> listMp3Recordings() {
        ArrayList<File> out = new ArrayList<File>();
        File[] files = getRecordingsDir().listFiles();
        if (files != null) {
            Arrays.sort(files);
            for (File f : files) {
                if (f.isFile() && f.getName().toLowerCase().endsWith(".mp3")) {
                    out.add(f);
                }
            }
            Collections.reverse(out);
        }
        return out;
    }

    public static File sliceMp3Realtone(File src, float startSec, float durSec) throws Exception {
        byte[] data = readAll(src);
        int pos = skipId3v2(data);
        double elapsed = 0.0;
        double endSec = startSec + durSec;
        ByteArrayOutputStream outBytes = new ByteArrayOutputStream();

        while (pos + 4 <= data.length) {
            int b0 = data[pos] & 0xFF;
            int b1 = data[pos + 1] & 0xFF;
            int b2 = data[pos + 2] & 0xFF;
            if (b0 == 0xFF && (b1 & 0xE0) == 0xE0) {
                int ver = (b1 >> 3) & 3;
                int layer = (b1 >> 1) & 3;
                int brIdx = (b2 >> 4) & 0xF;
                int srIdx = (b2 >> 2) & 3;
                int pad = (b2 >> 1) & 1;
                if (ver != 1 && layer == 1 && brIdx > 0 && brIdx < 15 && srIdx < 3) {
                    int[] br1 = {0,32,40,48,56,64,80,96,112,128,160,192,224,256,320,0};
                    int[] br2 = {0,8,16,24,32,40,48,56,64,80,96,112,128,144,160,0};
                    int kbps = (ver == 3) ? br1[brIdx] : br2[brIdx];
                    int baseSr = (srIdx == 0) ? 44100 : (srIdx == 1 ? 48000 : 32000);
                    int sr = (ver == 3) ? baseSr : (ver == 2 ? baseSr / 2 : baseSr / 4);
                    int frameLen = (ver == 3) ? (144 * kbps * 1000) / sr + pad : (72 * kbps * 1000) / sr + pad;
                    double frameDur = ((ver == 3) ? 1152.0 : 576.0) / sr;
                    if (frameLen >= 16 && pos + frameLen <= data.length) {
                        if (elapsed >= startSec && elapsed <= endSec) {
                            outBytes.write(data, pos, frameLen);
                        }
                        elapsed += frameDur;
                        pos += frameLen;
                        if (elapsed > endSec) break;
                        continue;
                    }
                }
            }
            pos++;
        }

        if (outBytes.size() == 0) {
            throw new Exception("Не знайдено MP3-фреймів у діапазоні");
        }
        File dst = new File(getRealtonesDir(), "RINGTONE_" + src.getName());
        FileOutputStream fos = new FileOutputStream(dst);
        fos.write(outBytes.toByteArray());
        fos.flush();
        fos.close();
        return dst;
    }

    private static int skipId3v2(byte[] d) {
        if (d.length >= 10 && d[0] == 'I' && d[1] == 'D' && d[2] == '3') {
            int sz = ((d[6] & 0x7F) << 21) | ((d[7] & 0x7F) << 14) | ((d[8] & 0x7F) << 7) | (d[9] & 0x7F);
            return Math.min(d.length, 10 + sz);
        }
        return 0;
    }

    private static byte[] readAll(File f) throws Exception {
        ByteArrayOutputStream bos = new ByteArrayOutputStream();
        FileInputStream fis = new FileInputStream(f);
        byte[] buf = new byte[8192];
        int r;
        while ((r = fis.read(buf)) > 0) bos.write(buf, 0, r);
        fis.close();
        return bos.toByteArray();
    }
}
