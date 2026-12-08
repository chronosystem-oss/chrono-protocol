/*
 * chrono-protocol
 * features.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/07.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

// Security features on fresh, memory-only dummy identities: safety number/QR,
// exporter call key, key update (post-compromise security), a 3-member group, the
// cleanup of unused KeyPackage private keys and a sealed envelope (sender hiding).
// Log lines carry only step names, counts, epochs and rejection statuses — never
// keys, state, ciphertext, safety-number digits, exporter output or plaintext.
import {evaluateSeparate,MlsError} from '/sdk/src/index.js';
const encoder = new TextEncoder();
const decoder = new TextDecoder();
const same = (a, b) => a.length === b.length && a.every((v, i) => v === b[i]);
function check(value) { if (!value) throw new Error('feature check failed'); }
function rejected(fn) {
  try { fn(); } catch (error) { if (error instanceof MlsError) return error.status; throw error; }
  throw new Error('rejection required');
}
const account = n => Array(16).fill(n);
const identity = n => [...encoder.encode('STIDENT1'), 1, ...account(n), ...Array(16).fill(n+10), 0,0,0,0,0,0,0,1];
const call = (request, state) => {
  const result = evaluateSeparate(encoder.encode(JSON.stringify(request)), state);
  return {...JSON.parse(decoder.decode(result.metadata)), state: result.state};
};
const PAIR = Array(16).fill(4);
const route = (sender, recipient, logical, epoch) => ({version:1, environment:1,
  thread_id:Array(16).fill(3),group_id:PAIR,group_generation:1,mls_epoch:epoch,
  sender_credential:identity(sender),recipient_credential:identity(recipient),
  logical_id:Array(16).fill(logical),attempt_id:Array(16).fill(logical+1)});
function person(n) {
  const boot = call({operation:'bootstrap_bound',identity:identity(n)});
  const pub = call({operation:'public_identity'}, boot.state);
  return {n, state: boot.state, identity: pub.identity, key: pub.public_key};
}
const pin = p => ({identity:p.identity, public_key:p.key});
function invite(p) {
  const kp = call({operation:'key_package'}, p.state); p.state = kp.state;
  return {...pin(p), key_package: kp.wire};
}
const safetyBody = (local, peer, scanned) => [...encoder.encode(JSON.stringify({version:1,
  local:{id:account(local.n),keys:[local.key]}, peer:{id:account(peer.n),keys:[peer.key]},
  ...(scanned ? {scanned} : {})}))];
const CALL_KEY = {label:'Chrono example call key v1', context:[1], length:32};

export function runSecurityFeatures(log) {
  const alice = person(1), bob = person(2);
  const kp = invite(bob);
  const opened = call({operation:'open_pinned',group_id:PAIR,peer_identity:identity(2),
    key_package:kp.key_package,public_key:bob.key}, alice.state);
  alice.state = call({operation:'merge'}, opened.state).state;
  bob.state = call({operation:'join_pinned',group_id:PAIR,peer_identity:identity(1),
    welcome:opened.welcome,public_key:alice.key}, bob.state).state;

  // 1. Safety number and QR: equal on both sides; a swapped key does not verify.
  const mine = call({operation:'safety_number',body:safetyBody(alice, bob)});
  const theirs = call({operation:'safety_number',body:safetyBody(bob, alice)});
  check(mine.wire.length === 60 && same(mine.wire, theirs.wire) && theirs.authenticator.length === 65);
  const scanned = call({operation:'verify_safety_qr',body:safetyBody(alice, bob, theirs.authenticator)});
  const mallory = person(9);
  const swapped = call({operation:'safety_number',body:safetyBody({...mallory, n:2}, alice)});
  const forged = call({operation:'verify_safety_qr',body:safetyBody(alice, bob, swapped.authenticator)});
  check(same(scanned.wire, [1]) && same(forged.wire, [0]));
  log(`1/6 Safety number: ${mine.wire.length} digits match on both sides · Bob's QR (${theirs.authenticator.length} bytes) verified · swapped key rejected`);

  // 2. Call key: the RFC 9420 exporter gives both members the same secret.
  const exportA = call({operation:'group_export_secret',group_id:PAIR,export:CALL_KEY}, alice.state);
  const exportB = call({operation:'group_export_secret',group_id:PAIR,export:CALL_KEY}, bob.state);
  check(exportA.secret.length === 32 && same(exportA.secret, exportB.secret) && exportA.epoch === 1);
  log(`2/6 Call key: both sides derived the same ${exportA.secret.length}-byte key at epoch ${exportA.epoch}`);

  // 3. Key update: a new epoch, a new call key, and the old state cannot read new messages.
  const update = call({operation:'update'}, alice.state);
  alice.state = call({operation:'merge'}, update.state).state;
  const bobBefore = bob.state;
  const control = call({operation:'receive_control',wire:update.wire}, bob.state); bob.state = control.state;
  // The update Commit is sent in epoch 1; both sides are in epoch 2 after merge/receive.
  const epoch = control.epoch;
  const newA = call({operation:'group_export_secret',group_id:PAIR,export:CALL_KEY}, alice.state);
  const newB = call({operation:'group_export_secret',group_id:PAIR,export:CALL_KEY}, bob.state);
  check(update.epoch === 1 && epoch === 2 && newA.epoch === 2 && newB.epoch === 2
    && same(newA.secret, newB.secret) && !same(newA.secret, exportA.secret));
  const body = [...encoder.encode('after key update')];
  const sent = call({operation:'send_bound',binding:route(1,2,9,epoch),body}, alice.state); alice.state = sent.state;
  const stale = rejected(() => call({operation:'receive_bound',binding:route(1,2,9,epoch),wire:sent.wire}, bobBefore));
  const got = call({operation:'receive_bound',binding:route(1,2,9,epoch),wire:sent.wire}, bob.state);
  check(same(got.plaintext, body));
  log(`3/6 Key update: epoch 1 → ${epoch} · call key changed on both sides · delivered after update · pre-update state rejected (status ${stale})`);

  // 4. Group of 3: every member is pinned; a removed member is locked out.
  const GROUP = Array(16).fill(61);
  const a = person(21), b = person(22), c = person(23);
  const created = call({operation:'roster_open',group_id:GROUP,roster:[invite(b), invite(c)]}, a.state);
  a.state = call({operation:'roster_merge',group_id:GROUP}, created.state).state;
  b.state = call({operation:'roster_join',group_id:GROUP,welcome:created.welcome,roster:[pin(a), pin(c)]}, b.state).state;
  c.state = call({operation:'roster_join',group_id:GROUP,welcome:created.welcome,roster:[pin(a), pin(b)]}, c.state).state;
  const hello = [...encoder.encode('hello from Carol')];
  const fromCarol = call({operation:'roster_send',group_id:GROUP,body:hello}, c.state); c.state = fromCarol.state;
  for (const member of [a, b]) {
    const read = call({operation:'roster_receive',group_id:GROUP,wire:fromCarol.wire}, member.state);
    check(same(read.plaintext, hello) && same(read.identity, c.identity)); member.state = read.state;
  }
  const removal = call({operation:'roster_remove',group_id:GROUP,roster:[pin(c)]}, a.state);
  a.state = call({operation:'roster_merge',group_id:GROUP}, removal.state).state;
  const wrongRoster = rejected(() => call({operation:'roster_receive_control',group_id:GROUP,
    wire:removal.wire,roster:[pin(a), pin(c)]}, b.state));
  b.state = call({operation:'roster_receive_control',group_id:GROUP,wire:removal.wire,roster:[pin(a)]}, b.state).state;
  const gone = call({operation:'roster_receive_control',group_id:GROUP,wire:removal.wire,roster:[]}, c.state);
  check(gone.removed === true);
  const carolSend = rejected(() => call({operation:'roster_send',group_id:GROUP,body:[1]}, gone.state));
  const after = [...encoder.encode('after removal')];
  const fromAlice = call({operation:'roster_send',group_id:GROUP,body:after}, a.state);
  const carolRead = rejected(() => call({operation:'roster_receive',group_id:GROUP,wire:fromAlice.wire}, gone.state));
  check(same(call({operation:'roster_receive',group_id:GROUP,wire:fromAlice.wire}, b.state).plaintext, after));
  log(`4/6 Group of 3: Carol's message read by Alice and Bob · wrong roster rejected (status ${wrongRoster}) · Carol removed: send rejected (status ${carolSend}), new message unreadable (status ${carolRead}) · Bob still reads`);

  // 5. Unused KeyPackages: list them, discard named ones, and a Welcome for a
  // discarded package can no longer be joined.
  const dave = person(31), eve = person(32);
  const published = [invite(dave), invite(dave), invite(dave)];
  const refs = published.map(p => call({operation:'verify_key_package',identity:p.identity,
    public_key:p.public_key,key_package:p.key_package}).key_package_ref);
  const listed = call({operation:'inspect_key_packages'}, dave.state);
  check(listed.key_packages.length === 3 && listed.key_packages.every(k => k.not_before < k.not_after)
    && refs.every(r => listed.key_packages.some(k => same(k.key_package_ref, r))));
  const plan = (refList, revision) => [...encoder.encode(JSON.stringify({key_package_refs:refList,expected_revision:revision}))];
  const discarded = call({operation:'discard_key_packages',body:plan(refs.slice(0, 2), listed.revision)}, dave.state);
  const left = call({operation:'inspect_key_packages'}, discarded.state);
  check(left.key_packages.length === 1 && same(left.key_packages[0].key_package_ref, refs[2]) && left.revision === listed.revision + 1);
  const staleRevision = rejected(() => call({operation:'discard_key_packages',body:plan([refs[2]], listed.revision)}, discarded.state));
  const unknown = rejected(() => call({operation:'discard_key_packages',body:plan([Array(32).fill(9)], left.revision)}, discarded.state));
  dave.state = discarded.state;
  const welcomeFor = (pkg, group) => call({operation:'open_pinned',group_id:Array(16).fill(group),peer_identity:identity(31),
    key_package:pkg.key_package,public_key:dave.key}, eve.state).welcome;
  const joinWith = (welcome, group) => call({operation:'join_pinned',group_id:Array(16).fill(group),peer_identity:identity(32),
    welcome,public_key:eve.key}, dave.state);
  const noKey = rejected(() => joinWith(welcomeFor(published[0], 71), 71));
  const joined = joinWith(welcomeFor(published[2], 72), 72);
  const consumed = call({operation:'inspect_key_packages'}, joined.state);
  check(consumed.key_packages.length === 0);
  log(`5/6 Unused KeyPackages: ${listed.key_packages.length} listed · 2 discarded, 1 kept · stale revision rejected (status ${staleRevision}) · unknown reference rejected (status ${unknown}) · Welcome for a discarded package rejected (status ${noKey}) · kept package joined, 0 left`);

  // 6. Sealed envelope: the whole MLS message is wrapped for Grace's mailbox, so a
  // relay sees neither group nor sender; it still opens after a newer Commit.
  const frank = person(41), grace = person(42);
  const SEALED = Array(16).fill(81), MAILBOX = Array(16).fill(9);
  const gk = invite(grace);
  const sopen = call({operation:'open_pinned',group_id:SEALED,peer_identity:identity(42),key_package:gk.key_package,public_key:grace.key}, frank.state);
  frank.state = call({operation:'merge'}, sopen.state).state;
  grace.state = call({operation:'join_pinned',group_id:SEALED,peer_identity:identity(41),welcome:sopen.welcome,public_key:frank.key}, grace.state).state;
  const json = value => [...encoder.encode(JSON.stringify(value))];
  // The signature covers Grace's mailbox and the access key the server checks envelopes with.
  const sealedKey = call({operation:'sealed_key_rotate',body:json({mailbox_id:MAILBOX})}, grace.state); grace.state = sealedKey.state;
  const sealedPublication = {credential:grace.identity,public_key:grace.key,key_version:sealedKey.key_version,
    mailbox_id:MAILBOX,access_key:sealedKey.secret,sealed_public_key:sealedKey.public_key,signature:sealedKey.signature};
  call({operation:'sealed_key_verify',body:json(sealedPublication)});
  const forgedVersion = rejected(() => call({operation:'sealed_key_verify',body:json({...sealedPublication,key_version:2})}));
  const sroute = (logical, epoch) => ({...route(41,42,logical,epoch),group_id:SEALED});
  const sealTo = wire => call({operation:'seal_envelope',body:json({sealed_public_key:sealedKey.public_key,
    key_version:sealedKey.key_version,mailbox_id:MAILBOX,payload:wire})}).wire;
  const openFor = (envelope, mailbox) => call({operation:'open_envelope',body:json({mailbox_id:mailbox,envelope})}, grace.state).plaintext;
  const hello2 = [...encoder.encode('sealed hello')];
  const m1 = call({operation:'send_bound',binding:sroute(31,1),body:hello2}, frank.state); frank.state = m1.state;
  const e1 = sealTo(m1.wire);
  const inner = openFor(e1, MAILBOX);
  check(same(inner, m1.wire) && e1.length > m1.wire.length);
  const r1 = call({operation:'receive_bound',binding:sroute(31,1),wire:inner}, grace.state); grace.state = r1.state;
  check(same(r1.plaintext, hello2));
  const otherMailbox = rejected(() => openFor(e1, Array(16).fill(8)));
  const late = [...encoder.encode('sent before the Commit')];
  const m2 = call({operation:'send_bound',binding:sroute(33,1),body:late}, frank.state); frank.state = m2.state;
  const e2 = sealTo(m2.wire);
  const up = call({operation:'update'}, frank.state); frank.state = call({operation:'merge'}, up.state).state;
  const ctl = call({operation:'receive_control',wire:up.wire}, grace.state); grace.state = ctl.state;
  const r2 = call({operation:'receive_bound',binding:sroute(33,1),wire:openFor(e2, MAILBOX)}, grace.state);
  check(ctl.epoch === 2 && same(r2.plaintext, late));
  log(`6/6 Sealed envelope: Grace's key (${sealedKey.public_key.length} bytes) verified, forged version rejected (status ${forgedVersion}) · Frank's message sealed, opened and authenticated · other mailbox rejected (status ${otherMailbox}) · epoch 1 message read after a Commit to epoch ${ctl.epoch}`);
  return 'Security features verified · safety number · call key · key update · group of 3 · KeyPackage cleanup · sealed envelope';
}
