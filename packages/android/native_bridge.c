/* Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd. SPDX-License-Identifier: MIT */
#include <jni.h>
#include <limits.h>
#include <stdlib.h>
#include "safetap_mls.h"
#include "safetap_e2ee_media.h"

typedef struct { uint8_t *ptr; size_t len; } PrivateBytes;
static void discard(PrivateBytes *value) {
    if (value->ptr != NULL) {
        volatile uint8_t *p = value->ptr;
        for (size_t i = 0; i < value->len; ++i) p[i] = 0;
        free(value->ptr);
    }
    value->ptr = NULL; value->len = 0;
}
static void argument(JNIEnv *env) {
    if ((*env)->ExceptionCheck(env)) return;
    jclass type = (*env)->FindClass(env, "java/lang/IllegalArgumentException");
    if (type != NULL) { (*env)->ThrowNew(env, type, "invalid native buffer shape"); (*env)->DeleteLocalRef(env, type); }
}
static int read_bytes(JNIEnv *env, jbyteArray input, size_t max, int nullable, PrivateBytes *out) {
    out->ptr = NULL; out->len = 0;
    if (input == NULL) { if (!nullable) argument(env); return nullable; }
    const jsize len = (*env)->GetArrayLength(env, input);
    if (len < 0 || (size_t)len > max) { argument(env); return 0; }
    out->len = (size_t)len;
    out->ptr = calloc(out->len ? out->len : 1, 1);
    if (out->ptr == NULL) {
        jclass type = (*env)->FindClass(env, "java/lang/OutOfMemoryError");
        if (type != NULL) { (*env)->ThrowNew(env, type, "native allocation failed"); (*env)->DeleteLocalRef(env, type); }
        return 0;
    }
    (*env)->GetByteArrayRegion(env, input, 0, len, (jbyte *)out->ptr);
    if ((*env)->ExceptionCheck(env)) { discard(out); return 0; }
    return 1;
}
static jbyteArray copy_result(JNIEnv *env, const uint8_t *ptr, size_t len) {
    if (len > INT_MAX || (len && ptr == NULL)) { argument(env); return NULL; }
    jbyteArray result = (*env)->NewByteArray(env, (jsize)len);
    if (result != NULL && len) (*env)->SetByteArrayRegion(env, result, 0, (jsize)len, (const jbyte *)ptr);
    return result;
}

JNIEXPORT jobjectArray JNICALL Java_jp_co_chrono_protocol_NativeBridge_evaluateSeparate(
        JNIEnv *env, jclass type, jbyteArray metadata, jbyteArray state) {
    (void)type;
    PrivateBytes meta = {0}, secret = {0}; jobjectArray result = NULL;
    /* Same bounds as the Rust FFI (MAX_REQUEST, MAX_STATE), which enforces them;
       scripts/tests keeps the values in step. */
    if (!read_bytes(env, metadata, 128 * 1024 * 1024, 0, &meta)) return NULL;
    if (!read_bytes(env, state, 32 * 1024 * 1024, 1, &secret)) { discard(&meta); return NULL; }
    StMlsEvaluation value = st_mls_evaluate_separate(meta.ptr, meta.len, secret.ptr, secret.len);
    discard(&meta); discard(&secret);
    jclass array_type = (*env)->FindClass(env, "[B");
    if (array_type != NULL) {
        result = (*env)->NewObjectArray(env, 2, array_type, NULL);
        if (result != NULL) {
            jbyteArray response = copy_result(env, value.response.ptr, value.response.len);
            if (response != NULL && !(*env)->ExceptionCheck(env)) {
                (*env)->SetObjectArrayElement(env, result, 0, response);
                jbyteArray next = copy_result(env, value.state.ptr, value.state.len);
                if (next != NULL) { (*env)->SetObjectArrayElement(env, result, 1, next); (*env)->DeleteLocalRef(env, next); }
            }
            if (response != NULL) (*env)->DeleteLocalRef(env, response);
        }
        (*env)->DeleteLocalRef(env, array_type);
    }
    st_mls_free_separate(value); // Parent once, never individual children.
    return result;
}

JNIEXPORT jbyteArray JNICALL Java_jp_co_chrono_protocol_NativeBridge_archiveKey(
        JNIEnv *env, jclass type, jbyteArray master) {
    (void)type; PrivateBytes input = {0};
    if (!read_bytes(env, master, 32, 0, &input)) return NULL;
    if (input.len != 32) { discard(&input); argument(env); return NULL; }
    uint8_t key[32] = {0};
    const int32_t status = st_e2ee_archive_key(input.ptr, key);
    discard(&input);
    jbyteArray result = status == 0 ? copy_result(env, key, sizeof(key)) : NULL;
    volatile uint8_t *p = key; for (size_t i = 0; i < sizeof(key); ++i) p[i] = 0;
    if (status != 0) argument(env);
    return result;
}

typedef struct { JNIEnv *env; jobject flag; jmethodID get; } Cancellation;
static uint8_t cancelled(void *context) {
    Cancellation *value = context;
    if ((*value->env)->ExceptionCheck(value->env)) return 1;
    if (value->flag == NULL) return 0;
    const jboolean result = (*value->env)->CallBooleanMethod(value->env, value->flag, value->get);
    return (*value->env)->ExceptionCheck(value->env) || result == JNI_TRUE;
}

JNIEXPORT jint JNICALL Java_jp_co_chrono_protocol_NativeBridge_transformVerified(
        JNIEnv *env, jclass type, jint mode, jint purpose, jbyteArray key,
        jbyteArray binding, jbyteArray input, jbyteArray output, jlong total,
        jbyteArray digest, jobject cancellation) {
    (void)type;
    PrivateBytes k = {0}, b = {0}, in = {0}, out = {0}, hash = {0};
    jint status = 1;
    if (mode < 0 || mode > 1 || purpose < 0 || purpose > 1 || total < 0) { argument(env); return 1; }
    if ((*env)->IsSameObject(env, digest, key) || (*env)->IsSameObject(env, digest, binding)
            || (*env)->IsSameObject(env, digest, input) || (*env)->IsSameObject(env, digest, output)) {
        argument(env); return 1;
    }
    if (!read_bytes(env, key, 32, 0, &k) || !read_bytes(env, binding, 65, 0, &b)
            || !read_bytes(env, input, 4096, 0, &in) || !read_bytes(env, output, 4096, 0, &out)
            || !read_bytes(env, digest, 32, 0, &hash)) goto cleanup;
    if (k.len != 32 || b.len != 65 || hash.len != 32 || !in.len || !out.len) { argument(env); goto cleanup; }
    Cancellation context = {env, cancellation, NULL};
    if (cancellation != NULL) {
        jclass cls = (*env)->GetObjectClass(env, cancellation);
        if (cls == NULL) goto cleanup;
        context.get = (*env)->GetMethodID(env, cls, "get", "()Z");
        (*env)->DeleteLocalRef(env, cls);
        if (context.get == NULL) goto cleanup;
    }
    status = st_e2ee_media_transform_verified_cancellable((uint8_t)mode, (uint8_t)purpose, k.ptr, b.ptr,
        in.ptr, in.len, out.ptr, out.len, (uint64_t)total, hash.ptr,
        cancelled, &context);
    if (status == 0 && !(*env)->ExceptionCheck(env)) (*env)->SetByteArrayRegion(env, digest, 0, 32, (const jbyte *)hash.ptr);
cleanup:
    discard(&k); discard(&b); discard(&in); discard(&out); discard(&hash);
    return status;
}

JNIEXPORT jobject JNICALL Java_jp_co_chrono_protocol_NativeBridge_history06Transcode(
        JNIEnv *env, jclass type, jint mode, jlong original, jlong preview, jbyteArray input) {
    (void)type;
    if (mode < 0 || mode > 1 || original < 0 || preview < 0) { argument(env); return NULL; }
    PrivateBytes bytes = {0};
    if (!read_bytes(env, input, 256 * 1024, 0, &bytes)) return NULL;
    StE2EEHistory06Limits limits = {(uint64_t)original, (uint64_t)preview};
    StE2EEHistoryBuffer value = st_e2ee_history06_transcode((uint8_t)mode, limits, bytes.ptr, bytes.len);
    discard(&bytes);
    jobject result = NULL;
    jclass cls = (*env)->FindClass(env, "jp/co/chrono/protocol/NativeBridge$BufferResult");
    if (cls != NULL) {
        jmethodID ctor = (*env)->GetMethodID(env, cls, "<init>", "(I[B)V");
        if (ctor != NULL) {
            jbyteArray body = copy_result(env, value.ptr, value.len);
            if (body != NULL && !(*env)->ExceptionCheck(env)) result = (*env)->NewObject(env, cls, ctor, value.status, body);
            if (body != NULL) (*env)->DeleteLocalRef(env, body);
        }
        (*env)->DeleteLocalRef(env, cls);
    }
    st_e2ee_history_free(value);
    return result;
}
