// Exercise the native C ABI independently of the Rust host and Android SDK.
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

extern bool hub_valid_port(uint16_t port);

int main(void) {
    unsigned accepted = 0;
    for (unsigned port = 0; port <= UINT16_MAX; ++port) {
        bool expected = port >= 5580 && port <= 5680 && port % 2 == 0;
        bool actual = hub_valid_port((uint16_t)port);
        if (actual != expected) {
            fprintf(stderr, "Unexpected result for port %u\n", port);
            return 1;
        }
        accepted += actual;
    }
    printf("Native C ABI passed for 65536 inputs (%u accepted)\n", accepted);
    return 0;
}
