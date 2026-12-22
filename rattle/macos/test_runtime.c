#include "Hub.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>
int main(void) {
    char input[] = "List of devices attached\nemulator-5580\tdevice\r\nb\toffline\nc\tunauthorized\nd\tdevice\ne\tdevice";
    HubDevices *v = hub_devices_parse(input, strlen(input));
    memset(input, 0, sizeof(input));
    assert(hub_devices_count(v) == 5);
    assert(!strcmp(hub_devices_serial(v, 0), "emulator-5580"));
    assert(hub_devices_online(v, 0) && !hub_devices_online(v, 2));
    assert(!hub_devices_serial(v, 5) && !hub_devices_online(v, 5));
    assert(!strcmp(hub_devices_serial(v, 4), "e"));
    hub_devices_free(v);
    const char duplicate[] = "a\tdevice\na\tdevice";
    assert(!hub_devices_parse(duplicate, sizeof(duplicate) - 1));
    assert(!hub_devices_parse("a\0b\tdevice", 10));
    assert(!hub_devices_parse(NULL, 1));
    hub_devices_free(hub_devices_parse(NULL, 0));
    puts("ADB runtime checks passed");
}
