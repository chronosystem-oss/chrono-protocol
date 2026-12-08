/*
 * chrono-protocol
 * SecurityFeatures.java
 *
 * Created by Kimiharu Miyakoshi on 2026/11/07.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

package jp.co.chrono.examples;
import jp.co.chrono.protocol.NativeBridge;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import org.json.JSONArray;
import org.json.JSONObject;

// Security features on fresh, memory-only dummy identities: safety number/QR,
// exporter call key, key update (post-compromise security), a 3-member group, the
// cleanup of unused KeyPackage private keys and a sealed envelope (sender hiding).
// Step lines carry only step names, counts, epochs and rejection statuses — never
// keys, state, ciphertext, safety-number digits, exporter output or plaintext.
public final class SecurityFeatures {
    private SecurityFeatures() { }
    public interface Steps { void step(String line); }
    private static void require(boolean value) {
        if (!value) throw new AssertionError("feature check failed");
    }
    private static JSONArray repeated(int value, int count) {
        JSONArray out = new JSONArray(); for (int i = 0; i < count; i++) out.put(value); return out;
    }
    private static JSONArray text(String value) {
        JSONArray out = new JSONArray();
        for (byte b : value.getBytes(StandardCharsets.UTF_8)) out.put(b & 255);
        return out;
    }
    private static boolean same(Object a, Object b) { return a.toString().equals(b.toString()); }
    private static JSONArray identity(int id) {
        JSONArray out = text("STIDENT1"); out.put(1);
        for (int i = 0; i < 16; i++) out.put(id);
        for (int i = 0; i < 16; i++) out.put(id + 10);
        for (int i = 0; i < 7; i++) out.put(0);
        return out.put(1);
    }
    private static final JSONArray PAIR = repeated(4, 16);
    private static final JSONArray GROUP = repeated(61, 16);
    private static JSONObject route(int sender, int receiver, int logical, int epoch) throws Exception {
        return new JSONObject().put("version",1).put("environment",1).put("thread_id",repeated(3,16))
            .put("group_id",PAIR).put("group_generation",1).put("mls_epoch",epoch)
            .put("sender_credential",identity(sender)).put("recipient_credential",identity(receiver))
            .put("logical_id",repeated(logical,16)).put("attempt_id",repeated(logical+1,16));
    }
    private static JSONObject operation(String name) throws Exception { return new JSONObject().put("operation",name); }
    private static JSONObject callKey() throws Exception {
        return new JSONObject().put("label","Chrono example call key v1").put("context",new JSONArray().put(1)).put("length",32);
    }

    /** One participant's ephemeral state; replaced only by a successful response. */
    private static final class Party {
        final int id; byte[] bytes; JSONArray identity; JSONArray key;
        Party(int id) { this.id = id; }
        JSONObject call(JSONObject request) throws Exception {
            JSONObject value = evaluate(request, bytes);
            require(value.getInt("status") == 0);
            return value;
        }
        /** Expected rejection: the native status is returned and the state is unchanged. */
        int rejected(JSONObject request) throws Exception {
            JSONObject value = evaluate(request, bytes);
            int status = value.getInt("status");
            require(status != 0 && value.length() == 1);
            return status;
        }
        private JSONObject evaluate(JSONObject request, byte[] state) throws Exception {
            byte[] metadata = request.toString().getBytes(StandardCharsets.UTF_8);
            byte[][] response;
            try { response = NativeBridge.evaluateSeparate(metadata, state); }
            finally { Arrays.fill(metadata,(byte)0); }
            require(response != null && response.length == 2 && response[0] != null && response[1] != null);
            JSONObject value = new JSONObject(new String(response[0],StandardCharsets.UTF_8));
            Arrays.fill(response[0],(byte)0);
            require(!value.has("state"));
            if (response[1].length > 0) {
                require(value.getInt("status") == 0);
                if (bytes != null) Arrays.fill(bytes,(byte)0);
                bytes = response[1];
            }
            return value;
        }
        Party copy() { Party out = new Party(id); out.bytes = bytes.clone(); out.identity = identity; out.key = key; return out; }
        JSONObject pin() throws Exception { return new JSONObject().put("identity",identity).put("public_key",key); }
        JSONObject invite() throws Exception {
            return pin().put("key_package", call(operation("key_package")).get("wire"));
        }
        void wipe() { if (bytes != null) Arrays.fill(bytes,(byte)0); }
    }
    private static Party person(int id) throws Exception {
        Party p = new Party(id);
        p.call(operation("bootstrap_bound").put("identity",identity(id)));
        JSONObject pub = p.call(operation("public_identity"));
        p.identity = pub.getJSONArray("identity"); p.key = pub.getJSONArray("public_key");
        return p;
    }
    private static JSONArray safetyBody(int local, JSONArray localKey, int peer, JSONArray peerKey, Object scanned) throws Exception {
        JSONObject body = new JSONObject().put("version",1)
            .put("local",new JSONObject().put("id",repeated(local,16)).put("keys",new JSONArray().put(localKey)))
            .put("peer",new JSONObject().put("id",repeated(peer,16)).put("keys",new JSONArray().put(peerKey)));
        if (scanned != null) body.put("scanned",scanned);
        return text(body.toString());
    }

    private static JSONArray discardPlan(JSONArray refs, long revision) throws Exception {
        return text(new JSONObject().put("key_package_refs",refs).put("expected_revision",revision).toString());
    }
    private static JSONObject sealedRoute(int logical, int epoch) throws Exception {
        return new JSONObject().put("version",1).put("environment",1).put("thread_id",repeated(3,16))
            .put("group_id",repeated(81,16)).put("group_generation",1).put("mls_epoch",epoch)
            .put("sender_credential",identity(41)).put("recipient_credential",identity(42))
            .put("logical_id",repeated(logical,16)).put("attempt_id",repeated(logical+1,16));
    }
    private static Object sealTo(Party stateless, JSONObject key, JSONArray mailbox, Object wire) throws Exception {
        JSONObject plan = new JSONObject().put("sealed_public_key",key.get("public_key")).put("key_version",key.getLong("key_version"))
            .put("mailbox_id",mailbox).put("payload",wire);
        return stateless.call(operation("seal_envelope").put("body",text(plan.toString()))).get("wire");
    }
    private static JSONObject openFor(Object envelope, JSONArray mailbox) throws Exception {
        return operation("open_envelope").put("body",text(new JSONObject().put("mailbox_id",mailbox).put("envelope",envelope).toString()));
    }
    public static String run(Steps steps) throws Exception {
        Party stateless = new Party(0);
        Party alice = person(1), bob = person(2), mallory = person(9);
        Party a = person(21), b = person(22), c = person(23);
        Party dave = person(31), eve = person(32);
        Party frank = person(41), grace = person(42);
        Party bobBefore = null;
        try {
            JSONObject opened = alice.call(operation("open_pinned").put("group_id",PAIR).put("peer_identity",identity(2))
                .put("key_package",bob.invite().get("key_package")).put("public_key",bob.key));
            alice.call(operation("merge"));
            bob.call(operation("join_pinned").put("group_id",PAIR).put("peer_identity",identity(1))
                .put("welcome",opened.get("welcome")).put("public_key",alice.key));

            // 1. Safety number and QR: equal on both sides; a swapped key does not verify.
            JSONObject mine = stateless.call(operation("safety_number").put("body",safetyBody(1,alice.key,2,bob.key,null)));
            JSONObject theirs = stateless.call(operation("safety_number").put("body",safetyBody(2,bob.key,1,alice.key,null)));
            int digits = mine.getJSONArray("wire").length(), qr = theirs.getJSONArray("authenticator").length();
            require(digits == 60 && qr == 65 && same(mine.get("wire"), theirs.get("wire")));
            JSONObject scanned = stateless.call(operation("verify_safety_qr")
                .put("body",safetyBody(1,alice.key,2,bob.key,theirs.get("authenticator"))));
            JSONObject swapped = stateless.call(operation("safety_number").put("body",safetyBody(2,mallory.key,1,alice.key,null)));
            JSONObject forged = stateless.call(operation("verify_safety_qr")
                .put("body",safetyBody(1,alice.key,2,bob.key,swapped.get("authenticator"))));
            require(same(scanned.get("wire"), new JSONArray().put(1)) && same(forged.get("wire"), new JSONArray().put(0)));
            steps.step("1/6 Safety number: " + digits + " digits match on both sides · Bob's QR (" + qr
                + " bytes) verified · swapped key rejected");

            // 2. Call key: the RFC 9420 exporter gives both members the same secret.
            JSONObject exportA = alice.call(operation("group_export_secret").put("group_id",PAIR).put("export",callKey()));
            JSONObject exportB = bob.call(operation("group_export_secret").put("group_id",PAIR).put("export",callKey()));
            int length = exportA.getJSONArray("secret").length();
            require(length == 32 && same(exportA.get("secret"), exportB.get("secret")) && exportA.getInt("epoch") == 1);
            steps.step("2/6 Call key: both sides derived the same " + length + "-byte key at epoch " + exportA.getInt("epoch"));

            // 3. Key update: a new epoch, a new call key, and the old state cannot read new messages.
            JSONObject update = alice.call(operation("update"));
            alice.call(operation("merge"));
            bobBefore = bob.copy();
            JSONObject control = bob.call(operation("receive_control").put("wire",update.get("wire")));
            // The update Commit is sent in epoch 1; both sides are in epoch 2 after merge/receive.
            int epoch = control.getInt("epoch");
            JSONObject newA = alice.call(operation("group_export_secret").put("group_id",PAIR).put("export",callKey()));
            JSONObject newB = bob.call(operation("group_export_secret").put("group_id",PAIR).put("export",callKey()));
            require(update.getInt("epoch") == 1 && epoch == 2 && newA.getInt("epoch") == 2 && newB.getInt("epoch") == 2
                && same(newA.get("secret"), newB.get("secret")) && !same(newA.get("secret"), exportA.get("secret")));
            JSONArray body = text("after key update");
            JSONObject sent = alice.call(operation("send_bound").put("binding",route(1,2,9,epoch)).put("body",body));
            int stale = bobBefore.rejected(operation("receive_bound").put("binding",route(1,2,9,epoch)).put("wire",sent.get("wire")));
            JSONObject got = bob.call(operation("receive_bound").put("binding",route(1,2,9,epoch)).put("wire",sent.get("wire")));
            require(same(got.get("plaintext"), body));
            steps.step("3/6 Key update: epoch 1 → " + epoch + " · call key changed on both sides · delivered after update"
                + " · pre-update state rejected (status " + stale + ")");

            // 4. Group of 3: every member is pinned; a removed member is locked out.
            JSONObject created = a.call(operation("roster_open").put("group_id",GROUP)
                .put("roster",new JSONArray().put(b.invite()).put(c.invite())));
            a.call(operation("roster_merge").put("group_id",GROUP));
            b.call(operation("roster_join").put("group_id",GROUP).put("welcome",created.get("welcome"))
                .put("roster",new JSONArray().put(a.pin()).put(c.pin())));
            c.call(operation("roster_join").put("group_id",GROUP).put("welcome",created.get("welcome"))
                .put("roster",new JSONArray().put(a.pin()).put(b.pin())));
            JSONArray hello = text("hello from Carol");
            JSONObject fromCarol = c.call(operation("roster_send").put("group_id",GROUP).put("body",hello));
            for (Party member : new Party[] {a, b}) {
                JSONObject read = member.call(operation("roster_receive").put("group_id",GROUP).put("wire",fromCarol.get("wire")));
                require(same(read.get("plaintext"), hello) && same(read.get("identity"), c.identity));
            }
            JSONObject removal = a.call(operation("roster_remove").put("group_id",GROUP).put("roster",new JSONArray().put(c.pin())));
            a.call(operation("roster_merge").put("group_id",GROUP));
            int wrongRoster = b.rejected(operation("roster_receive_control").put("group_id",GROUP)
                .put("wire",removal.get("wire")).put("roster",new JSONArray().put(a.pin()).put(c.pin())));
            b.call(operation("roster_receive_control").put("group_id",GROUP).put("wire",removal.get("wire"))
                .put("roster",new JSONArray().put(a.pin())));
            JSONObject gone = c.call(operation("roster_receive_control").put("group_id",GROUP)
                .put("wire",removal.get("wire")).put("roster",new JSONArray()));
            require(gone.getBoolean("removed"));
            int carolSend = c.rejected(operation("roster_send").put("group_id",GROUP).put("body",new JSONArray().put(1)));
            JSONArray after = text("after removal");
            JSONObject fromAlice = a.call(operation("roster_send").put("group_id",GROUP).put("body",after));
            int carolRead = c.rejected(operation("roster_receive").put("group_id",GROUP).put("wire",fromAlice.get("wire")));
            require(same(b.call(operation("roster_receive").put("group_id",GROUP).put("wire",fromAlice.get("wire"))).get("plaintext"), after));
            steps.step("4/6 Group of 3: Carol's message read by Alice and Bob · wrong roster rejected (status " + wrongRoster
                + ") · Carol removed: send rejected (status " + carolSend + "), new message unreadable (status " + carolRead
                + ") · Bob still reads");
            // 5. Unused KeyPackages: list them, discard named ones, and a Welcome for a
            // discarded package can no longer be joined.
            JSONObject[] published = {dave.invite(), dave.invite(), dave.invite()};
            JSONArray refs = new JSONArray();
            for (JSONObject p : published) {
                refs.put(stateless.call(operation("verify_key_package").put("identity",dave.identity).put("public_key",dave.key)
                    .put("key_package",p.get("key_package"))).get("key_package_ref"));
            }
            JSONObject listed = dave.call(operation("inspect_key_packages"));
            JSONArray items = listed.getJSONArray("key_packages");
            require(items.length() == 3);
            for (int i = 0; i < items.length(); i++) {
                JSONObject k = items.getJSONObject(i);
                require(k.getLong("not_before") < k.getLong("not_after"));
                boolean found = false;
                for (int j = 0; j < refs.length(); j++) found |= same(k.get("key_package_ref"), refs.get(j));
                require(found);
            }
            long revision = listed.getLong("revision");
            dave.call(operation("discard_key_packages").put("body",discardPlan(new JSONArray().put(refs.get(0)).put(refs.get(1)),revision)));
            JSONObject left = dave.call(operation("inspect_key_packages"));
            require(left.getJSONArray("key_packages").length() == 1 && left.getLong("revision") == revision + 1
                && same(left.getJSONArray("key_packages").getJSONObject(0).get("key_package_ref"), refs.get(2)));
            int staleRevision = dave.rejected(operation("discard_key_packages").put("body",discardPlan(new JSONArray().put(refs.get(2)),revision)));
            int unknown = dave.rejected(operation("discard_key_packages").put("body",
                discardPlan(new JSONArray().put(repeated(9,32)),left.getLong("revision"))));
            Object noKeyWelcome = eve.call(operation("open_pinned").put("group_id",repeated(71,16)).put("peer_identity",identity(31))
                .put("key_package",published[0].get("key_package")).put("public_key",dave.key)).get("welcome");
            int noKey = dave.rejected(operation("join_pinned").put("group_id",repeated(71,16)).put("peer_identity",identity(32))
                .put("welcome",noKeyWelcome).put("public_key",eve.key));
            Object keptWelcome = eve.call(operation("open_pinned").put("group_id",repeated(72,16)).put("peer_identity",identity(31))
                .put("key_package",published[2].get("key_package")).put("public_key",dave.key)).get("welcome");
            dave.call(operation("join_pinned").put("group_id",repeated(72,16)).put("peer_identity",identity(32))
                .put("welcome",keptWelcome).put("public_key",eve.key));
            require(dave.call(operation("inspect_key_packages")).getJSONArray("key_packages").length() == 0);
            steps.step("5/6 Unused KeyPackages: " + items.length() + " listed · 2 discarded, 1 kept · stale revision rejected (status "
                + staleRevision + ") · unknown reference rejected (status " + unknown
                + ") · Welcome for a discarded package rejected (status " + noKey + ") · kept package joined, 0 left");
            // 6. Sealed envelope: the whole MLS message is wrapped for Grace's mailbox, so a
            // relay sees neither group nor sender; it still opens after a newer Commit.
            JSONArray sealedGroup = repeated(81,16), mailbox = repeated(9,16);
            JSONObject sopen = frank.call(operation("open_pinned").put("group_id",sealedGroup).put("peer_identity",identity(42))
                .put("key_package",grace.invite().get("key_package")).put("public_key",grace.key));
            frank.call(operation("merge"));
            grace.call(operation("join_pinned").put("group_id",sealedGroup).put("peer_identity",identity(41))
                .put("welcome",sopen.get("welcome")).put("public_key",frank.key));
            // The signature covers Grace's mailbox and the access key the server checks envelopes with.
            JSONObject sealedKey = grace.call(operation("sealed_key_rotate").put("body",text(new JSONObject().put("mailbox_id",mailbox).toString())));
            JSONObject sealedPublication = new JSONObject().put("credential",grace.identity).put("public_key",grace.key)
                .put("key_version",sealedKey.getLong("key_version")).put("mailbox_id",mailbox).put("access_key",sealedKey.get("secret"))
                .put("sealed_public_key",sealedKey.get("public_key"))
                .put("signature",sealedKey.get("signature"));
            stateless.call(operation("sealed_key_verify").put("body",text(sealedPublication.toString())));
            int forgedVersion = stateless.rejected(operation("sealed_key_verify").put("body",text(new JSONObject(sealedPublication.toString()).put("key_version",2).toString())));
            JSONObject m1 = frank.call(operation("send_bound").put("binding",sealedRoute(31,1)).put("body",text("sealed hello")));
            Object e1 = sealTo(stateless, sealedKey, mailbox, m1.get("wire"));
            Object inner = grace.call(openFor(e1, mailbox)).get("plaintext");
            require(same(inner, m1.get("wire")) && ((JSONArray) e1).length() > m1.getJSONArray("wire").length());
            require(same(grace.call(operation("receive_bound").put("binding",sealedRoute(31,1)).put("wire",inner)).get("plaintext"), text("sealed hello")));
            int otherMailbox = grace.rejected(openFor(e1, repeated(8,16)));
            JSONObject m2 = frank.call(operation("send_bound").put("binding",sealedRoute(33,1)).put("body",text("sent before the Commit")));
            Object e2 = sealTo(stateless, sealedKey, mailbox, m2.get("wire"));
            JSONObject up = frank.call(operation("update"));
            frank.call(operation("merge"));
            JSONObject sealedControl = grace.call(operation("receive_control").put("wire",up.get("wire")));
            Object reopened = grace.call(openFor(e2, mailbox)).get("plaintext");
            require(sealedControl.getInt("epoch") == 2 && same(grace.call(operation("receive_bound").put("binding",sealedRoute(33,1))
                .put("wire",reopened)).get("plaintext"), text("sent before the Commit")));
            steps.step("6/6 Sealed envelope: Grace's key (" + sealedKey.getJSONArray("public_key").length()
                + " bytes) verified, forged version rejected (status " + forgedVersion + ") · Frank's message sealed, opened and authenticated"
                + " · other mailbox rejected (status " + otherMailbox + ") · epoch 1 message read after a Commit to epoch " + sealedControl.getInt("epoch"));
            return "Security features verified · safety number · call key · key update · group of 3 · KeyPackage cleanup · sealed envelope";
        } finally {
            for (Party p : new Party[] {alice, bob, mallory, a, b, c, dave, eve, frank, grace, bobBefore}) if (p != null) p.wipe();
        }
    }
}
