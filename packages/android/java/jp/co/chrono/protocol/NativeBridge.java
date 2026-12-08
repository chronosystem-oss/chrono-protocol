/*
 * chrono-protocol
 * NativeBridge.java
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

package jp.co.chrono.protocol;

import java.util.concurrent.atomic.AtomicBoolean;

/** Stateless worker-thread JNI bridge. No account admission, storage or network IO.
 * The caller must protect returned state, atomically adopt it with outbox/history,
 * enforce current owner/generation and erase its own copies when no longer needed.
 * Do not log input/result arrays. JNI copies are wiped, but JVM copies/GC are not
 * guaranteed erased. Call from an IO worker, never the UI thread. */
public final class NativeBridge {
    static { System.loadLibrary("chrono_protocol_jni"); }
    private NativeBridge() { throw new AssertionError("no instances"); }

    /** Returns {JSON metadata, separate private state}; free is handled natively.
     * Metadata <=128MiB, state <=32MiB. These are defensive bridge bounds, not a
     * change to MLS wire format. Null state means no existing snapshot. */
    public static native byte[][] evaluateSeparate(byte[] metadata, byte[] state);

    /** Public ABI archive KDF, master must be exactly32 bytes. */
    public static native byte[] archiveKey(byte[] master);

    /** Native verified/cancellable file API. Paths are UTF8 absolute app-private
     * byte strings, not server-provided names; caller owns authenticated metadata.
     * digest is an independent32-byte array: filled on seal, expected digest on
     * open. Native status0 means success,6 cancel,3 IO uncertainty requiring
     * reconciliation. No plaintext publish occurs on auth failure or early cancel.
     * The synchronous callback polls AtomicBoolean on this same worker thread. */
    public static native int transformVerified(int mode, int purpose, byte[] key,
            byte[] binding, byte[] inputPath, byte[] outputPath, long plaintextLength,
            byte[] digest, AtomicBoolean cancellation);

    /** Private history06 protobuf/JSON codec; validation is not authentication or
     * authorization. Private decoded bytes must remain in encrypted owner storage. */
    public static native BufferResult history06Transcode(int mode, long originalLimit,
            long previewLimit, byte[] input);

    public static final class BufferResult {
        public final int status;
        public final byte[] bytes;
        public BufferResult(int status, byte[] bytes) {
            this.status = status;
            this.bytes = bytes;
        }
    }
}
