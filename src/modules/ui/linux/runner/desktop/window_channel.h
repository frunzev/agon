#ifndef RUNNER_DESKTOP_WINDOW_CHANNEL_H_
#define RUNNER_DESKTOP_WINDOW_CHANNEL_H_

#include <flutter_linux/flutter_linux.h>
#include <gtk/gtk.h>

FlMethodChannel* window_channel_new(FlBinaryMessenger* messenger,
                                    GtkWindow* main_window);

#endif
