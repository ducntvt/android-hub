// Compare the normalized dimensions supplied by Profile, including invalid sizes.
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

extern bool hub_is_tablet(uint32_t, uint32_t);
extern uint32_t hub_display_density(uint32_t, uint32_t);

static bool check(uint32_t a, uint32_t b) {
    bool small = a == 800 && b == 1280;
    bool tablet = small || (a == 1600 && b == 2560);
    if (hub_is_tablet(a, b) != tablet || hub_display_density(a, b) != (small ? 160u : 320u)) {
        fprintf(stderr, "Unexpected screen result for %u x %u\n", a, b);
        return false;
    }
    return true;
}

int main(void) {
    unsigned cases = 0;
    for (uint32_t b = 0; b <= 2560; ++b) {
        for (uint32_t a = 0; a <= b; ++a) {
            if (!check(a, b)) return 1;
            ++cases;
        }
    }
    // Catch accidental truncation to 16 bits.
    if (!check(800, 65536 + 1280) || !check(65536 + 1600, 65536 + 2560)
        || !check(UINT32_MAX, UINT32_MAX)) return 1;
    printf("Screen ABI passed for %u dimension pairs\n", cases + 3);
    return 0;
}
