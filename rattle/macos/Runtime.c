#include "Hub.h"
#include <stdlib.h>
#include <string.h>

// Private Darwin representation. Only the generated bridge and this file
// exchange these values. The app sees opaque lists and borrowed C strings.
typedef struct { char *data; size_t length, capacity; } Text;
struct HubDevices { Text *items; size_t length, capacity; bool online[1024]; };

void hub_text_init(Text *s) { *s = (Text){0}; }
void hub_text_drop(Text *s) {
    free(s->data);
    hub_text_init(s);
}

bool hub_text_push_str(Text *s, const char *bytes, size_t n) {
    if (!bytes || n > 4096 - s->length) return false;
    size_t size = s->length + n + 1;
    if (size > s->capacity) {
        size_t cap = size < 16 ? 16 : size;
        char *data = realloc(s->data, cap);
        if (!data) return false;
        s->data = data;
        s->capacity = cap;
    }
    memcpy(s->data + s->length, bytes, n);
    s->length += n;
    s->data[s->length] = 0;
    return true;
}

bool hub_vec_push(HubDevices *v, Text *s) {
    if (v->length == v->capacity) {
        if (v->capacity >= 1024) return false;
        size_t cap = v->capacity ? v->capacity * 2 : 4;
        Text *items = realloc(v->items, cap * sizeof(*items));
        if (!items) return false;
        v->items = items;
        v->capacity = cap;
    }
    v->items[v->length++] = *s;
    hub_text_init(s);
    return true;
}

void hub_devices_free(HubDevices *v) {
    if (!v) return;
    for (size_t i = 0; i < v->length; ++i) hub_text_drop(&v->items[i]);
    free(v->items);
    free(v);
}

extern size_t hub_remember(HubDevices *, const char *, size_t);

static bool append(HubDevices *v, const char *src, size_t n, bool online) {
    if (!n || n > 255 || src[0] == '-') return false;
    for (size_t i = 0; i < n; ++i)
        if ((unsigned char)src[i] < 33 || (unsigned char)src[i] > 126) return false;
    for (size_t i = 0; i < v->length; ++i)
        if (v->items[i].length == n && !memcmp(v->items[i].data, src, n)) return false;
    size_t index = v->length;
    if (hub_remember(v, src, n) != index + 1) return false;
    v->online[index] = online;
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
    return i < hub_devices_count(v) ? v->items[i].data : NULL;
}
bool hub_devices_online(const HubDevices *v, size_t i) {
    return i < hub_devices_count(v) && v->online[i];
}
