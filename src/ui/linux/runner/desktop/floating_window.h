#ifndef RUNNER_DESKTOP_FLOATING_WINDOW_H_
#define RUNNER_DESKTOP_FLOATING_WINDOW_H_

#include <flutter_linux/flutter_linux.h>
#include <gtk/gtk.h>

GtkWidget* floating_window_new(GtkWindowType type);

gboolean floating_window_look_like(GtkWidget* window,
                                   FlValue* picture,
                                   GError** error);

void keep_window_over_other_apps(GtkWindow* window);

#endif
