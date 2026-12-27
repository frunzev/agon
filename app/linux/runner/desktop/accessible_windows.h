#ifndef RUNNER_DESKTOP_ACCESSIBLE_WINDOWS_H_
#define RUNNER_DESKTOP_ACCESSIBLE_WINDOWS_H_

#include "accessible_pointer.h"
#include "screen_window.h"

struct AccessibleWindow {
  AccessiblePointer application;
  AccessiblePointer window;
};

AccessibleWindow find_window_in_front();

AccessibleWindow find_accessible_window(const ScreenWindow& screen_window);

#endif
