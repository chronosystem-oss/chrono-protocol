/*
 * chrono-protocol
 * DummyConversation.java
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

package jp.co.chrono.examples;
import jp.co.chrono.protocol.NativeBridge;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import org.json.JSONArray;
import org.json.JSONObject;

// Ephemeral state; all pins come directly from the two local participants.
public final class DummyConversation {
    private DummyConversation() { }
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
    public static String run() throws Exception {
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
            JSONArray wire = sent.getJSONArray("wire");
            JSONArray corrupted = new JSONArray(wire.toString());
            corrupted.put(corrupted.length()-1, corrupted.getInt(corrupted.length()-1) ^ 1);
            b.call(operation("receive_bound").put("binding",route(1,2,5)).put("wire",corrupted),false);
            JSONObject received = b.call(operation("receive_bound").put("binding",route(1,2,5)).put("wire",sent.get("wire")));
            require(received.getJSONArray("plaintext").toString().equals(repeated(65,7).toString()));
            b.call(operation("receive_bound").put("binding",route(1,2,5)).put("wire",sent.get("wire")),false);
            JSONObject reply = b.call(operation("send_bound").put("binding",route(2,1,7)).put("body",repeated(66,9)));
            received = a.call(operation("receive_bound").put("binding",route(2,1,7)).put("wire",reply.get("wire")));
            require(received.getJSONArray("plaintext").toString().equals(repeated(66,9).toString()));
            return "Session established · encrypted message delivered · reply verified · replay/routing rejected";
        } finally { a.wipe(); b.wipe(); }
    }
}
