// Local EmulatorController/streamScreenshot. See emulator_controller.proto.
#include "Hub.h"
#include <curl/curl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { edge = 1280, maxMessage = edge * edge * 4 + 65536 };

typedef struct { const uint8_t *p; size_t left; } Bytes;
typedef struct {
    void *context;
    HubOnFrame frame;
    HubIsActive active;
    uint8_t header[5], *body;
    size_t used, length;
} Stream;

static bool integer(Bytes *b, uint64_t *result) {
    *result = 0;
    for (unsigned shift = 0; shift < 64 && b->left; shift += 7) {
        unsigned byte = *b->p++;
        b->left--;
        if (shift == 63 && byte > 1) return false;
        *result |= (uint64_t)(byte & 127) << shift;
        if (!(byte & 128)) return true;
    }
    return false;
}

static bool field(Bytes *b, uint64_t *key, uint64_t *value, Bytes *data) {
    if (!integer(b, key) || !(*key >> 3)) return false;
    uint64_t n = 0;
    switch (*key & 7) {
        case 0: return integer(b, value);
        case 1: n = 8; break;
        case 2: if (!integer(b, &n)) return false; break;
        case 5: n = 4; break;
        default: return false;
    }
    if (n > b->left) return false;
    *data = (Bytes){b->p, n};
    b->p += n;
    b->left -= n;
    return true;
}

static bool image(Stream *s) {
    Bytes b = {s->body, s->length}, pixels = {0}, format = {0}, data = {0};
    uint64_t key, value = 0, w = 0, h = 0, rgba = 0;
    while (b.left) {
        if (!field(&b, &key, &value, &data)) return false;
        if (key == 10) format = data;
        if (key == 34) pixels = data;
    }
    while (format.left) {
        if (!field(&format, &key, &value, &data)) return false;
        if (key == 8) rgba = value;
        if (key == 24) w = value;
        if (key == 32) h = value;
    }
    if (!pixels.left) return true;
    return rgba == 1 && w <= edge && h <= edge &&
        hub_frame_fits((uint32_t)w, (uint32_t)h, edge * edge, pixels.left) &&
        s->frame(s->context, pixels.p, (uint32_t)w, (uint32_t)h);
}

// A curl chunk may contain a partial header or multiple gRPC messages.
static size_t receive(char *p, size_t size, size_t count, void *opaque) {
    Stream *s = opaque;
    size_t remaining = size * count;
    while (remaining) {
        if (s->used < 5) {
            s->header[s->used++] = (uint8_t)*p++;
            --remaining;
            if (s->used != 5) continue;
            s->length = 0;
            for (int i = 1; i < 5; ++i) s->length = s->length * 256 + s->header[i];
            if (s->header[0] || s->length > maxMessage || !s->length) return 0;
        }
        size_t n = s->length - (s->used - 5);
        if (n > remaining) n = remaining;
        memcpy(s->body + (s->used - 5), p, n);
        s->used += n;
        p += n;
        remaining -= n;
        if (s->used == s->length + 5) {
            if (!image(s)) return 0;
            s->used = 0;
        }
    }
    return size * count;
}

static int progress(void *opaque, curl_off_t a, curl_off_t b, curl_off_t c, curl_off_t d) {
    (void)a; (void)b; (void)c; (void)d;
    Stream *s = opaque;
    return !s->active(s->context);
}

int hub_stream(uint16_t port, const char *token, void *context, HubOnFrame frame, HubIsActive active) {
    if (!token || !*token || strlen(token) > 2048 || strpbrk(token, "\r\n")) return -1;
    char url[128], authorization[2100];
    snprintf(url, sizeof url, "http://127.0.0.1:%u/android.emulation.control.EmulatorController/streamScreenshot", port);
    snprintf(authorization, sizeof authorization, "authorization: Bearer %s", token);
    // Uncompressed gRPC envelope, RGBA8888, 1280 × 1280 bounds preserving aspect.
    const uint8_t request[] = {0,0,0,0,8, 8,1, 24,0x80,10, 32,0x80,10};
    Stream s = {.context=context, .frame=frame, .active=active, .body=malloc(maxMessage)};
    CURL *curl = curl_easy_init();
    struct curl_slist *headers = NULL;
    int result = -1;
    if (!curl || !s.body) goto done;
    const char *fields[] = {"content-type: application/grpc", "te: trailers", authorization};
    for (size_t i = 0; i < 3; ++i) {
        struct curl_slist *next = curl_slist_append(headers, fields[i]);
        if (!next) goto done;
        headers = next;
    }
#define SET(option, arg) if (curl_easy_setopt(curl, CURLOPT_##option, arg) != CURLE_OK) goto done
    SET(URL, url);
    SET(PROXY, "");
    SET(NOSIGNAL, 1L);
    SET(CONNECTTIMEOUT_MS, 1500L);
    SET(HTTP_VERSION, (long)CURL_HTTP_VERSION_2_PRIOR_KNOWLEDGE);
    SET(HTTPHEADER, headers);
    SET(POSTFIELDSIZE, (long)sizeof request);
    SET(POSTFIELDS, request);
    SET(WRITEFUNCTION, receive);
    SET(WRITEDATA, &s);
    SET(NOPROGRESS, 0L);
    SET(XFERINFOFUNCTION, progress);
    SET(XFERINFODATA, &s);
    result = curl_easy_perform(curl);
#undef SET
done:
    if (curl) curl_easy_cleanup(curl);
    curl_slist_free_all(headers);
    free(s.body);
    return result;
}
