#ifndef RUNNER_DESKTOP_COMPUTER_INPUT_H_
#define RUNNER_DESKTOP_COMPUTER_INPUT_H_

#include <gdk/gdk.h>

gboolean click_at(GdkPoint device_pixel, GError** error);

gboolean scroll_at(GdkPoint device_pixel, int lines, GError** error);

gboolean type_text(const gchar* text, GError** error);

#endif
