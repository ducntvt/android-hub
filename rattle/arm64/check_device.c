#include "../macos/Hub.h"
#include <stdio.h>

int main(void) {
    const uint32_t dims[] = {0, 1, 480, 1280, 8191, 8192, 8193, UINT32_MAX};
    unsigned count = 0;
    for (int s = 0; s < 4; ++s) {
        for (size_t i = 0; i < sizeof dims / sizeof *dims; ++i) {
            for (size_t j = 0; j < sizeof dims / sizeof *dims; ++j) {
                uint32_t w = dims[i], h = dims[j];
                bool ready = (s & 2) && w && h && w <= 8192 && h <= 8192;
                uint32_t expected = (s & 1) ? (ready ? 2 : 1) : 0;
                if (hub_device_state(s & 1, s & 2, w, h) != expected) return 1;
                ++count;
            }
        }
    }
    printf("Device ABI passed for %u states\n", count);
    return 0;
}
