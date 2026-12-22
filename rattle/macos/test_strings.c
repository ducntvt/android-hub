#include "Hub.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

extern size_t hub_remember(HubDevices *, const char *, size_t);

int main(void) {
    HubDevices *list = hub_devices_parse(NULL, 0);
    assert(list);
    char name[256] = "điện thoại";
    assert(hub_remember(list, name, strlen(name)) == 1);
    memset(name, 0, sizeof name);
    assert(strcmp(hub_devices_serial(list, 0), "điện thoại") == 0);
    for (int i = 1; i < 1024; ++i) {
        int n = snprintf(name, sizeof name, "emulator-%d", i);
        assert(hub_remember(list, name, n) == (size_t)i + 1);
    }
    assert(hub_remember(list, name, 1) == 0);
    assert(hub_devices_count(list) == 1024);
    assert(!strcmp(hub_devices_serial(list, 1023), "emulator-1023"));
    assert(!strcmp(hub_devices_serial(list, 0), "điện thoại"));
    hub_devices_free(list);
    puts("Vec<String> ownership and capacity checks passed");
}
