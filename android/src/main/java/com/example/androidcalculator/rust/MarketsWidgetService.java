package com.example.androidcalculator.rust;

import android.content.Context;
import android.content.Intent;
import android.widget.RemoteViews;
import android.widget.RemoteViewsService;
import java.io.File;
import java.math.BigDecimal;
import java.math.RoundingMode;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import org.json.JSONArray;
import org.json.JSONObject;

/** List data for the markets widget; reads files/markets_widget.json written by the Rust app. */
public class MarketsWidgetService extends RemoteViewsService {
    @Override public RemoteViewsFactory onGetViewFactory(Intent intent) {
        return new Factory(getApplicationContext());
    }

    static final class Item {
        String symbol;
        Double price;
        String currency = "";
        Double change;
    }

    static List<Item> load(Context c) {
        List<Item> out = new ArrayList<>();
        try {
            File f = new File(c.getFilesDir(), "markets_widget.json");
            JSONObject o = new JSONObject(new String(Files.readAllBytes(f.toPath()), StandardCharsets.UTF_8));
            JSONArray a = o.optJSONArray("items");
            if (a != null) {
                for (int i = 0; i < a.length(); i++) {
                    JSONObject e = a.optJSONObject(i);
                    if (e == null) continue;
                    Item it = new Item();
                    it.symbol = e.optString("symbol", "?");
                    if (!e.isNull("price")) it.price = e.optDouble("price");
                    it.currency = e.optString("currency", "");
                    if (!e.isNull("change_pct")) it.change = e.optDouble("change_pct");
                    out.add(it);
                }
            }
        } catch (Throwable ignored) {}
        return out;
    }

    static String fmtPrice(double p) {
        if (p >= 1000) return String.format(Locale.US, "%,.0f", p).replace(',', ' ');
        if (p >= 1) return String.format(Locale.US, "%,.2f", p).replace(',', ' ');
        return new BigDecimal(p).setScale(6, RoundingMode.HALF_UP).stripTrailingZeros().toPlainString();
    }

    private static final class Factory implements RemoteViewsFactory {
        private final Context c;
        private List<Item> items = new ArrayList<>();
        Factory(Context c) { this.c = c; }
        @Override public void onCreate() {}
        @Override public void onDataSetChanged() { items = load(c); }
        @Override public void onDestroy() {}
        @Override public int getCount() { return items.size(); }
        @Override public RemoteViews getViewAt(int i) {
            RemoteViews rv = new RemoteViews(c.getPackageName(), R.layout.markets_widget_row);
            if (i < 0 || i >= items.size()) return rv;
            Item it = items.get(i);
            rv.setTextViewText(R.id.mwr_symbol, it.symbol);
            String price = it.price == null ? "—" : fmtPrice(it.price) + (it.currency.isEmpty() ? "" : " " + it.currency);
            rv.setTextViewText(R.id.mwr_price, price);
            if (it.change == null) {
                rv.setTextViewText(R.id.mwr_change, "");
            } else {
                rv.setTextViewText(R.id.mwr_change, String.format(Locale.US, "%+.2f%%", it.change));
                rv.setTextColor(R.id.mwr_change, it.change >= 0 ? 0xFF4CAF50 : 0xFFEF5350);
            }
            rv.setOnClickFillInIntent(R.id.mwr_root, new Intent());
            return rv;
        }
        @Override public RemoteViews getLoadingView() { return null; }
        @Override public int getViewTypeCount() { return 1; }
        @Override public long getItemId(int i) { return i; }
        @Override public boolean hasStableIds() { return true; }
    }
}
