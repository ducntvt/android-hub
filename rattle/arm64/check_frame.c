// Check the two exported functions using division for the RGBA reference.
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

extern uint64_t hub_frame_pixels(uint32_t, uint32_t);
extern bool hub_frame_fits(uint32_t, uint32_t, uint64_t, uint64_t);

static bool check(uint32_t w, uint32_t h) {
    uint64_t pixels = (uint64_t)w * h;
    if (hub_frame_pixels(w, h) != pixels) return false;
    uint64_t budgets[] = {0, pixels ? pixels - 1 : 0, pixels, UINT64_MAX};
    // Deliberately include the wrapped byte count for unrepresentable sizes.
    uint64_t sizes[] = {0, pixels * 4, pixels * 4 - 1, pixels * 4 + 1, UINT64_MAX};
    for (unsigned i = 0; i < sizeof budgets / sizeof *budgets; ++i) {
        for (unsigned j = 0; j < sizeof sizes / sizeof *sizes; ++j) {
            bool expected = pixels && pixels <= budgets[i] && sizes[j] % 4 == 0
                            && sizes[j] / 4 == pixels;
            if (hub_frame_fits(w, h, budgets[i], sizes[j]) != expected) return false;
        }
    }
    return true;
}

int main(void) {
    uint32_t sides[] = {0, 1, 2, 480, 720, 800, 854, 1080, 1280, 1600, 1920, 2560,
                        65535, 65536, 65537, 0x7fffffff, 0x80000000, 0x80000001, UINT32_MAX};
    unsigned n = sizeof sides / sizeof *sides;
    for (unsigned i = 0; i < n; ++i) {
        for (unsigned j = 0; j < n; ++j) {
            if (!check(sides[i], sides[j])) {
                fprintf(stderr, "Frame mismatch at %u x %u\n", sides[i], sides[j]);
                return 1;
            }
        }
    }
    printf("Frame ABI passed for %u dimension pairs including RGBA overflow\n", n * n);
    return 0;
}
