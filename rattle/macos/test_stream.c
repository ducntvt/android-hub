// Test the internal decoder without an emulator or a network connection.
#include "Stream.c"
#include <assert.h>

static bool check(void *ctx, const uint8_t *p, uint32_t w, uint32_t h) {
    assert(w == 1 && h == 1 && !memcmp(p, "RGBA", 4));
    ++*(unsigned *)ctx;
    return true;
}

int main(void) {
    char message[] = {0,0,0,0,14, 10,6,8,1,24,1,32,1, 34,4,'R','G','B','A'};
    char both[2 * sizeof message];
    memcpy(both, message, sizeof message);
    memcpy(both + sizeof message, message, sizeof message);
    uint8_t body[sizeof both];
    unsigned frames = 0;
    Stream s = {.body = body, .frame = check, .context = &frames};
    for (size_t i = 0; i < sizeof both; ++i) {
        frames = 0;
        assert(receive(both, 1, i, &s) == i);
        assert(receive(both+i, 1, sizeof both-i, &s) == sizeof both-i);
        assert(frames == 2 && s.used == 0);
    }
    message[10] = 2; // Wrong pixel count.
    assert(!receive(message, 1, sizeof message, &s));
    s.used = 0;
    message[14] = 127; // Truncated field.
    assert(!receive(message, 1, sizeof message, &s));
    s.used = 0;
    message[1] = 1; // Oversized envelope.
    assert(!receive(message, 1, 5, &s));
    assert(frames == 2);
    puts("Stream framing and image bounds passed");
}
