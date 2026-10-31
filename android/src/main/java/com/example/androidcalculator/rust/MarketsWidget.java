package com.example.androidcalculator.rust;

import android.app.PendingIntent;
import android.appwidget.AppWidgetManager;
import android.appwidget.AppWidgetProvider;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.widget.RemoteViews;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.Locale;
import org.json.JSONObject;

/** Home screen widget: starred stock/crypto prices; tap opens the app. Data: files/markets_widget.json (written by the Rust app). */
public class MarketsWidget extends AppWidgetProvider {
    /** Lithuanian when the in-app language is Lithuanian, or follows the phone when the app does. */
    static boolean lt(Context c) {
        try {
            File f = new File(c.getFilesDir(), "saved.json");
            JSONObject o = new JSONObject(new String(Files.readAllBytes(f.toPath()), StandardCharsets.UTF_8));
            int lang = o.optInt("lang", -1);
            if (lang == 1) return true;
            if (lang > 1) return false;
        } catch (Throwable ignored) {}
        return Locale.getDefault().getLanguage().equals("lt");
    }

    /** Ask all widget instances to reload their lists (called by the app after a price refresh). */
    static void sync(Context c) {
        AppWidgetManager m = AppWidgetManager.getInstance(c);
        int[] ids = m.getAppWidgetIds(new ComponentName(c, MarketsWidget.class));
        if (ids.length > 0) m.notifyAppWidgetViewDataChanged(ids, R.id.mw_list);
    }

    @Override public void onUpdate(Context c, AppWidgetManager m, int[] ids) {
        boolean lt = lt(c);
        for (int id : ids) {
            RemoteViews v = new RemoteViews(c.getPackageName(), R.layout.markets_widget);
            v.setTextViewText(R.id.mw_title, lt ? "Rinkos" : "Markets");
            v.setTextViewText(R.id.mw_empty, lt ? "Kol kas nėra pažymėtų instrumentų" : "No starred tickers yet");
            Intent svc = new Intent(c, MarketsWidgetService.class);
            svc.putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, id);
            svc.setData(Uri.parse(svc.toUri(Intent.URI_INTENT_SCHEME)));
            v.setRemoteAdapter(R.id.mw_list, svc);
            v.setEmptyView(R.id.mw_list, R.id.mw_empty);
            Intent open = new Intent(c, android.app.NativeActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            PendingIntent pi = PendingIntent.getActivity(c, 0, open, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
            v.setPendingIntentTemplate(R.id.mw_list, pi);
            v.setOnClickPendingIntent(R.id.mw_title, pi);
            m.updateAppWidget(id, v);
        }
    }
}
