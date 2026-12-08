/*
 * chrono-protocol
 * DemoActivity.java
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

package jp.co.chrono.examples;
import android.app.Activity;
import android.os.Bundle;
import android.util.Log;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public final class DemoActivity extends Activity {
    private static final String TAG = "ChronoExample";
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        if (getActionBar() != null) getActionBar().hide();
        LinearLayout view = new LinearLayout(this); view.setOrientation(LinearLayout.VERTICAL);
        final int gap = Math.round(16 * getResources().getDisplayMetrics().density);
        view.setPadding(gap,gap,gap,gap);
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            view.setOnApplyWindowInsetsListener((v, insets) -> {
                android.graphics.Insets bars = insets.getInsets(android.view.WindowInsets.Type.systemBars());
                v.setPadding(bars.left+gap,bars.top+gap,bars.right+gap,bars.bottom+gap);
                return insets;
            });
        }
        TextView status = new TextView(this); status.setText("Local Alice ↔ Bob · memory only · no server");
        Button run = new Button(this); run.setText("Run encrypted conversation");
        Button features = new Button(this); features.setText("Run security features");
        TextView steps = new TextView(this);
        run.setOnClickListener(v -> {
            run.setEnabled(false); features.setEnabled(false); steps.setText("");
            status.setText("Establishing a fresh local session…");
            worker.execute(() -> {
                String message;
                try { message = DummyConversation.run(); }
                catch (Exception | AssertionError failure) { message = "Demo failed. No private details logged."; }
                final String result = message;
                runOnUiThread(() -> {
                    if (isFinishing() || isDestroyed()) return;
                    status.setText(result); run.setEnabled(true); features.setEnabled(true);
                });
            });
        });
        features.setOnClickListener(v -> {
            run.setEnabled(false); features.setEnabled(false); steps.setText("");
            status.setText("Checking security features on fresh identities…");
            worker.execute(() -> {
                String message;
                try {
                    // Step lines are fixed text with counts only; they never carry keys or state.
                    message = SecurityFeatures.run(line -> {
                        Log.i(TAG, line);
                        runOnUiThread(() -> {
                            if (isFinishing() || isDestroyed()) return;
                            steps.append(steps.length() == 0 ? line : "\n" + line);
                        });
                    });
                } catch (Exception | AssertionError failure) { message = "Security features failed. No private details logged."; }
                final String result = message;
                Log.i(TAG, result);
                runOnUiThread(() -> {
                    if (isFinishing() || isDestroyed()) return;
                    status.setText(result); run.setEnabled(true); features.setEnabled(true);
                });
            });
        });
        view.addView(status); view.addView(run); view.addView(features); view.addView(steps);
        // Scrollable so all five feature lines stay reachable on small screens.
        android.widget.ScrollView scroll = new android.widget.ScrollView(this); scroll.addView(view); setContentView(scroll);
    }
    @Override public void onDestroy() { worker.shutdownNow(); super.onDestroy(); }
}
