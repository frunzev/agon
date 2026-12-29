#ifndef RUNNER_DESKTOP_ROUND_BUTTON_H_
#define RUNNER_DESKTOP_ROUND_BUTTON_H_

#include <flutter_linux/flutter_linux.h>
#include <gtk/gtk.h>

GtkWidget* round_button_new(FlMethodChannel* channel);

void round_button_show(GtkWidget* round_button);

void place_below_round_button(GtkWindow* window);

#endif
