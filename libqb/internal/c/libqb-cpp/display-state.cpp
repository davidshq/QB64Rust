// The last screen drawn and the display lock: state of libqb.cpp, which includes this file.
std::atomic<int32> screen_last_valid = 0;
uint8 *screen_last = (uint8 *)malloc(1);
uint32 screen_last_size = 1;

std::atomic<int32> lock_display = 0;
std::atomic<int32> lock_display_required = 0;

// cost delay, made obsolete by managing thread priorities (consider removal)
#define cost_limit 10000
#define cost_delay 0
uint32 cost = 0;
