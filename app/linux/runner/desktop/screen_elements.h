#ifndef RUNNER_DESKTOP_SCREEN_ELEMENTS_H_
#define RUNNER_DESKTOP_SCREEN_ELEMENTS_H_

#include <flutter_linux/flutter_linux.h>
#include <gdk/gdk.h>

FlValue* read_focused_element(GError** error);

FlValue* find_element_at(GdkPoint device_pixel, GError** error);

#endif
