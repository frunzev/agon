#include "round_button.h"

#include "floating_window.h"
#include "main_screen.h"

static const char kPressSignal[] = "button-release-event";
static const char kPressedMethod[] = "roundButtonPressed";
static const int kButtonSide = 52;
static const int kScreenMargin = 16;

static gboolean report_press_cb(GtkWidget* round_button,
                                GdkEvent* event,
                                FlMethodChannel* channel) {
  fl_method_channel_invoke_method(channel, kPressedMethod, nullptr, nullptr,
                                  nullptr, nullptr);
  return TRUE;
}

GtkWidget* round_button_new(FlMethodChannel* channel) {
  GtkWidget* round_button = floating_window_new(GTK_WINDOW_TOPLEVEL);
  gtk_widget_add_events(round_button,
                        GDK_BUTTON_PRESS_MASK | GDK_BUTTON_RELEASE_MASK);
  g_signal_connect(round_button, kPressSignal, G_CALLBACK(report_press_cb),
                   channel);
  return round_button;
}

void round_button_show(GtkWidget* round_button) {
  GdkRectangle area = find_free_area_of_main_screen();
  gtk_window_move(GTK_WINDOW(round_button),
                  area.x + area.width - kButtonSide - kScreenMargin,
                  area.y + kScreenMargin);
  gtk_widget_show(round_button);
}

void place_below_round_button(GtkWindow* window) {
  int width = 0;
  int height = 0;
  gtk_window_get_size(window, &width, &height);

  GdkRectangle area = find_free_area_of_main_screen();
  gtk_window_move(window, area.x + area.width - width - kScreenMargin,
                  area.y + kButtonSide + 2 * kScreenMargin);
}
