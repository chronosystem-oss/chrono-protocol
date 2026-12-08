/*
 * chrono-protocol
 * NativeBridgeProbe.java
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

package jp.co.chrono.protocol;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.Arrays;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicReference;
import org.json.JSONArray;
import org.json.JSONObject;

/** Public dummy material only. Also callable inside the fresh debug test APK. */
public final class NativeBridgeProbe {
    public static volatile String phase = "start";
    public static volatile int rawNamespaceIOStatus = -1;
    private NativeBridgeProbe() { }
    private static native int filesystemProbe(byte[] directory);
    private static void require(boolean value) {
        if (!value) throw new AssertionError("JNI fixture contract failed");
    }
    private static JSONArray repeated(int value, int count) {
        JSONArray out = new JSONArray(); for (int i = 0; i < count; i++) out.put(value); return out;
    }
    private static JSONArray identity(int id) {
        JSONArray out = new JSONArray();
        for (byte b : "STIDENT1".getBytes(StandardCharsets.UTF_8)) out.put(b & 255);
        out.put(1);
        for (int i = 0; i < 16; i++) out.put(id);
        for (int i = 0; i < 16; i++) out.put(id + 10);
        for (int i = 0; i < 7; i++) out.put(0);
        return out.put(1);
    }
    private static JSONObject route(int sender, int receiver, int logical) throws Exception {
        return new JSONObject().put("version",1).put("environment",1).put("thread_id",repeated(3,16))
            .put("group_id",repeated(4,16)).put("group_generation",1).put("mls_epoch",1)
            .put("sender_credential",identity(sender)).put("recipient_credential",identity(receiver))
            .put("logical_id",repeated(logical,16)).put("attempt_id",repeated(logical+1,16));
    }
    private static final class State {
        byte[] bytes;
        JSONObject call(JSONObject request, boolean success) throws Exception {
            byte[] metadata = request.toString().getBytes(StandardCharsets.UTF_8);
            byte[][] response;
            try { response = NativeBridge.evaluateSeparate(metadata, bytes); }
            finally { Arrays.fill(metadata,(byte)0); }
            require(response != null && response.length == 2 && response[0] != null && response[1] != null);
            JSONObject value = new JSONObject(new String(response[0],StandardCharsets.UTF_8));
            require(!value.has("state") && (value.getInt("status") == 0) == success);
            if (response[1].length > 0) {
                require(success);
                if (bytes != null) Arrays.fill(bytes,(byte)0);
                bytes = response[1];
            } else require(success || response[1].length == 0);
            Arrays.fill(response[0],(byte)0);
            return value;
        }
        JSONObject call(JSONObject request) throws Exception { return call(request,true); }
        void wipe() { if (bytes != null) Arrays.fill(bytes,(byte)0); }
    }
    private static JSONObject operation(String name) throws Exception { return new JSONObject().put("operation",name); }
    private static void rejected(Runnable call) {
        try { call.run(); throw new AssertionError("invalid JNI shape accepted"); }
        catch (IllegalArgumentException expected) { /* Native checks must remain active. */ }
    }
    private static byte[] utf8(Path path) { return path.toString().getBytes(StandardCharsets.UTF_8); }

    public static void run(Path directory) throws Exception {
        require(directory.isAbsolute() && Files.isDirectory(directory));
        phase = "mls";
        State a = new State(), b = new State();
        try {
            a.call(operation("bootstrap_bound").put("identity",identity(1)));
            b.call(operation("bootstrap_bound").put("identity",identity(2)));
            JSONObject ap = a.call(operation("public_identity"));
            JSONObject bp = b.call(operation("public_identity"));
            JSONObject keyPackage = b.call(operation("key_package"));
            JSONObject opened = a.call(operation("open_pinned").put("group_id",repeated(4,16))
                .put("peer_identity",identity(2)).put("key_package",keyPackage.get("wire"))
                .put("public_key",bp.get("public_key")));
            b.call(operation("join_pinned").put("group_id",repeated(4,16)).put("peer_identity",identity(1))
                .put("welcome",opened.get("welcome")).put("public_key",ap.get("public_key")));
            a.call(operation("merge"));
            JSONObject sent = a.call(operation("send_bound").put("binding",route(1,2,5)).put("body",repeated(65,7)));
            b.call(operation("receive_bound").put("binding",route(1,2,5).put("thread_id",repeated(99,16)))
                .put("wire",sent.get("wire")),false);
            JSONObject received = b.call(operation("receive_bound").put("binding",route(1,2,5)).put("wire",sent.get("wire")));
            require(received.getJSONArray("plaintext").toString().equals(repeated(65,7).toString()));
            b.call(operation("receive_bound").put("binding",route(1,2,5)).put("wire",sent.get("wire")),false);
            JSONObject reply = b.call(operation("send_bound").put("binding",route(2,1,7)).put("body",repeated(66,9)));
            received = a.call(operation("receive_bound").put("binding",route(2,1,7)).put("wire",reply.get("wire")));
            require(received.getJSONArray("plaintext").toString().equals(repeated(66,9).toString()));
            AtomicReference<Throwable> failure = new AtomicReference<Throwable>();
            Thread[] readers = new Thread[2];
            for (int i=0;i<readers.length;i++) {
                readers[i] = new Thread(() -> {
                    try {
                        for(int j=0;j<32;j++) {
                            byte[][] value = NativeBridge.evaluateSeparate("{\"operation\":\"public_identity\"}".getBytes(StandardCharsets.UTF_8),a.bytes);
                            require(new JSONObject(new String(value[0],StandardCharsets.UTF_8)).getInt("status")==0 && value[1].length==0);
                            Arrays.fill(value[0],(byte)0);
                        }
                    } catch(Throwable error) { failure.set(error); }
                });
                readers[i].start();
            }
            for(Thread thread:readers)thread.join();
            require(failure.get()==null);
        } finally { a.wipe(); b.wipe(); }
        phase = "input-shapes";
        rejected(() -> NativeBridge.evaluateSeparate(null,null));
        rejected(() -> NativeBridge.evaluateSeparate(new byte[8*1024*1024+1],null));
        rejected(() -> NativeBridge.archiveKey(new byte[31]));
        byte[] key = new byte[32], binding = new byte[65]; Arrays.fill(key,(byte)7);Arrays.fill(binding,(byte)1);
        require(Arrays.equals(NativeBridge.archiveKey(key),NativeBridge.archiveKey(key)));
        byte[] body = new byte[1024*1024+17]; for(int i=0;i<body.length;i++)body[i]=(byte)(i%251);
        phase = "media-archive-cancel";
        Path source = directory.resolve("ダミー.data");Files.write(source,body);
        System.loadLibrary("chrono_protocol_probe_io");
        rawNamespaceIOStatus=filesystemProbe(utf8(directory));
        // Diagnostic observes the raw OS alias; the SDK must handle its verified ancestor.
        // Success is established by the actual authenticated file operations below.
        for(int purpose=0;purpose<2;purpose++) {
            byte[] digest = new byte[32];Path cipher=directory.resolve("cipher-"+purpose),plain=directory.resolve("plain-"+purpose);
            int sealStatus=NativeBridge.transformVerified(0,purpose,key,binding,utf8(source),utf8(cipher),body.length,digest,new AtomicBoolean(false));
            phase="seal-"+purpose+"-status-"+sealStatus;
            require(sealStatus==0);
            require(NativeBridge.transformVerified(1,purpose,key,binding,utf8(cipher),utf8(plain),body.length,digest.clone(),new AtomicBoolean(false))==0);
            require(Arrays.equals(Files.readAllBytes(plain),body));
            byte[] changed=digest.clone();changed[0]^=1;Path refused=directory.resolve("refused-"+purpose);
            require(NativeBridge.transformVerified(1,purpose,key,binding,utf8(cipher),utf8(refused),body.length,changed,null)==2 && !Files.exists(refused));
            Path cancelled=directory.resolve("cancelled-"+purpose);
            require(NativeBridge.transformVerified(0,purpose,key,binding,utf8(source),utf8(cancelled),body.length,new byte[32],new AtomicBoolean(true))==6 && !Files.exists(cancelled));
        }
        phase = "no-follow-and-no-replace";
        Path alias=directory.resolve("input-alias"),refused=directory.resolve("alias-refused");
        Files.createSymbolicLink(alias,source);
        require(NativeBridge.transformVerified(0,0,key,binding,utf8(alias),utf8(refused),body.length,new byte[32],null)==3 && !Files.exists(refused));
        Path parentAlias=directory.resolve("parent-alias");Files.createSymbolicLink(parentAlias,directory);
        require(NativeBridge.transformVerified(0,0,key,binding,utf8(source),utf8(parentAlias.resolve("parent-refused")),body.length,new byte[32],null)==3
            && !Files.exists(directory.resolve("parent-refused")));
        Path existing=directory.resolve("existing");Files.write(existing,new byte[]{88});
        require(NativeBridge.transformVerified(0,0,key,binding,utf8(source),utf8(existing),body.length,new byte[32],null)==4
            && Arrays.equals(Files.readAllBytes(existing),new byte[]{88}));
        require(NativeBridge.transformVerified(0,0,key,binding,utf8(source),utf8(source),body.length,new byte[32],null)==4
            && Arrays.equals(Files.readAllBytes(source),body));
        rejected(() -> NativeBridge.transformVerified(0,0,key,binding,utf8(source),utf8(directory.resolve("alias")),body.length,key,null));
        phase = "history-codec";
        NativeBridge.BufferResult malformed=NativeBridge.history06Transcode(1,1024,1024,"{\"unknown\":true}".getBytes(StandardCharsets.UTF_8));
        require(malformed.status!=0 && malformed.bytes.length==0);
        Arrays.fill(key,(byte)0);Arrays.fill(binding,(byte)0);Arrays.fill(body,(byte)0);
        phase = "complete";
    }
    public static void main(String[] args) throws Exception {
        require(args.length==1);run(Paths.get(args[0]));
        System.out.println("chrono-protocol Java JNI probe: passed");
    }
}
