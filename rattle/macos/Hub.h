#pragma once
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>

bool hub_valid_port(uint16_t);
bool hub_is_tablet(uint32_t, uint32_t);
uint32_t hub_display_density(uint32_t, uint32_t);
uint64_t hub_frame_pixels(uint32_t, uint32_t);
bool hub_frame_fits(uint32_t, uint32_t, uint64_t, uint64_t);
uint32_t hub_device_state(bool, bool, uint32_t, uint32_t);

// Own the serial strings independently of the ADB response buffer.
typedef struct HubDevices HubDevices;
HubDevices *hub_devices_parse(const char *bytes, size_t length);
size_t hub_devices_count(const HubDevices *);
const char *hub_devices_serial(const HubDevices *, size_t index);
bool hub_devices_online(const HubDevices *, size_t index);
void hub_devices_free(HubDevices *);

// The frame bytes are borrowed until the callback returns.
typedef bool (*HubOnFrame)(void *, const uint8_t *, uint32_t, uint32_t);
typedef bool (*HubIsActive)(void *);
int hub_stream(uint16_t port, const char *token, void *context, HubOnFrame frame, HubIsActive active);
