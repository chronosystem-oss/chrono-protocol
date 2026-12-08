/*
 * chrono-protocol
 * ProbeActivity.java
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

package jp.co.chrono.protocol;

import android.app.Activity;
import android.os.Bundle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicBoolean;

/** Fresh debug APK only; no network or runtime permissions, no production UI. */
public final class ProbeActivity extends Activity {
    private static final AtomicBoolean started = new AtomicBoolean();
    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        if (!started.compareAndSet(false,true)) { finish(); return; }
        new Thread(() -> {
            boolean passed = false;
            String failureKind = "none";
            try {
                Path directory = getCacheDir().toPath().resolve("jni-"+UUID.randomUUID());
                Files.createDirectory(directory);
                NativeBridgeProbe.run(directory);
                passed = true;
            } catch(Throwable error) {
                // No throwable text, native buffers, paths or private content logged.
                failureKind = error.getClass().getSimpleName();
            }
            try {
                String result = "{\"passed\":"+passed+",\"phase\":\""+NativeBridgeProbe.phase
                    +"\",\"rawNamespaceIOStatus\":"+NativeBridgeProbe.rawNamespaceIOStatus+",\"failureKind\":\""+failureKind+"\",\"appPrivateStorage\":true,\"physicalDeviceUsed\":false}";
                Files.write(getFilesDir().toPath().resolve("probe-result.json"),result.getBytes(StandardCharsets.UTF_8));
            } catch(Exception error) { /* Missing result is a failure to the host. */ }
            runOnUiThread(this::finish);
        }).start();
    }
}
