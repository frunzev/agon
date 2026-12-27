#ifndef RUNNER_DESKTOP_SCREEN_WINDOW_H_
#define RUNNER_DESKTOP_SCREEN_WINDOW_H_

#include <gdk/gdk.h>

struct ScreenWindow {
  guint process_id;
  GdkRectangle frame;
};

gboolean find_window_that_gets_click(GdkPoint device_pixel,
                                     ScreenWindow* found_window,
                                     GError** error);

void remember_window_in_front();

void bring_remembered_window_back();

#endif
