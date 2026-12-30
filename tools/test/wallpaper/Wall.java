import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.os.Looper;

/** 에뮬레이터의 배경 화면을 한 색(rrggbb)으로 바꾼다(android-smoke.sh — 0407). adb에는 배경 화면을 바꾸는 명령이 없다. */
public class Wall {
    public static void main(String[] args) throws Exception {
        Looper.prepareMainLooper();
        Class<?> at = Class.forName("android.app.ActivityThread");
        Object main = at.getMethod("systemMain").invoke(null);
        Context ctx = (Context) at.getMethod("getSystemContext").invoke(main);
        Bitmap b = Bitmap.createBitmap(540, 960, Bitmap.Config.ARGB_8888);
        b.eraseColor(Color.parseColor("#" + args[0]));
        int id = android.app.WallpaperManager.getInstance(ctx).setBitmap(b, null, true);
        System.out.println("wallpaper " + args[0] + " id " + id);
        System.exit(0);
    }
}
