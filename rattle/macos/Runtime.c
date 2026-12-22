#include "Hub.h"
#include <stdlib.h>
#include <string.h>

typedef struct { char *serial; bool online; } Device;
struct HubDevices { size_t length, capacity; Device *items; };

void hub_devices_free(HubDevices *v) {
    if (!v) return;
    for (size_t i = 0; i < v->length; ++i) free(v->items[i].serial);
    free(v->items);
    free(v);
}

static bool append(HubDevices *v, const char *src, size_t n, bool online) {
    if (!n || n > 255 || src[0] == '-') return false;
    for (size_t i = 0; i < n; ++i)
        if ((unsigned char)src[i] < 33 || (unsigned char)src[i] > 126) return false;
    for (size_t i = 0; i < v->length; ++i)
        if (strlen(v->items[i].serial) == n && !memcmp(v->items[i].serial, src, n)) return false;
    if (v->length == v->capacity) {
        if (v->capacity >= 1024) return false;
        size_t cap = v->capacity ? v->capacity * 2 : 4;
        Device *items = realloc(v->items, cap * sizeof(*items));
        if (!items) return false;
        v->items = items;
        v->capacity = cap;
    }
    char *serial = malloc(n + 1);
    if (!serial) return false;
    memcpy(serial, src, n);
    serial[n] = 0;
    v->items[v->length++] = (Device){serial, online};
    return true;
}

HubDevices *hub_devices_parse(const char *bytes, size_t length) {
    if ((!bytes && length) || length > 1024 * 1024) return NULL;
    HubDevices *v = calloc(1, sizeof(*v));
    if (!v) return NULL;
    for (size_t start = 0, end; start < length; start = end + 1) {
        end = start;
        while (end < length && bytes[end] != '\n') ++end;
        size_t n = end - start;
        if (n && bytes[end - 1] == '\r') --n;
        const char *line = bytes + start;
        const char *tab = memchr(line, '\t', n);
        if (!tab) continue;
        size_t size = (size_t)(tab - line);
        bool online = n - size == 7 && !memcmp(tab + 1, "device", 6);
        if (!append(v, line, size, online)) {
            hub_devices_free(v);
            return NULL;
        }
    }
    return v;
}

size_t hub_devices_count(const HubDevices *v) { return v ? v->length : 0; }
const char *hub_devices_serial(const HubDevices *v, size_t i) {
    return i < hub_devices_count(v) ? v->items[i].serial : NULL;
}
bool hub_devices_online(const HubDevices *v, size_t i) {
    return i < hub_devices_count(v) && v->items[i].online;
}
