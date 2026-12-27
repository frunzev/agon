#ifndef RUNNER_DESKTOP_COMPUTER_CHANNEL_H_
#define RUNNER_DESKTOP_COMPUTER_CHANNEL_H_

#include <flutter_linux/flutter_linux.h>

#include "agon_cursor.h"

FlMethodChannel* computer_channel_new(FlBinaryMessenger* messenger,
                                      AgonCursor* cursor);

#endif
