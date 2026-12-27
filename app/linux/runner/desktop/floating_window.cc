#include "floating_window.h"

static const char kDrawSignal[] = "draw";
static const int kPicturePixelsPerPoint = 2;

static gboolean clear_background_cb(GtkWidget* window,
                                    cairo_t* canvas,
                                    gpointer user_data) {
  cairo_save(canvas);
  cairo_set_operator(canvas, CAIRO_OPERATOR_CLEAR);
  cairo_paint(canvas);
  cairo_restore(canvas);
  return FALSE;
}

GtkWidget* floating_window_new(GtkWindowType type) {
  GtkWidget* window = gtk_window_new(type);
  GtkWindow* floating_window = GTK_WINDOW(window);
  gtk_window_set_decorated(floating_window, FALSE);
  gtk_window_set_resizable(floating_window, FALSE);
  gtk_window_set_accept_focus(floating_window, FALSE);
  gtk_window_set_type_hint(floating_window, GDK_WINDOW_TYPE_HINT_UTILITY);
  keep_window_over_other_apps(floating_window);

  GdkVisual* transparent =
      gdk_screen_get_rgba_visual(gtk_widget_get_screen(window));
  if (transparent != nullptr) {
    gtk_widget_set_visual(window, transparent);
  }
  gtk_widget_set_app_paintable(window, TRUE);
  g_signal_connect(window, kDrawSignal, G_CALLBACK(clear_background_cb),
                   nullptr);

  GtkWidget* image = gtk_image_new();
  gtk_container_add(GTK_CONTAINER(window), image);
  gtk_widget_show(image);
  return window;
}

gboolean floating_window_look_like(GtkWidget* window,
                                   FlValue* picture,
                                   GError** error) {
  g_autoptr(GInputStream) stream = g_memory_input_stream_new_from_data(
      fl_value_get_uint8_list(picture), fl_value_get_length(picture), nullptr);
  g_autoptr(GdkPixbuf) pixels =
      gdk_pixbuf_new_from_stream(stream, nullptr, error);
  if (pixels == nullptr) {
    return FALSE;
  }

  cairo_surface_t* surface = gdk_cairo_surface_create_from_pixbuf(
      pixels, kPicturePixelsPerPoint, nullptr);
  GtkWidget* image = gtk_bin_get_child(GTK_BIN(window));
  gtk_image_set_from_surface(GTK_IMAGE(image), surface);
  cairo_surface_destroy(surface);
  return TRUE;
}

void keep_window_over_other_apps(GtkWindow* window) {
  gtk_window_set_keep_above(window, TRUE);
  gtk_window_stick(window);
  gtk_window_set_skip_taskbar_hint(window, TRUE);
  gtk_window_set_skip_pager_hint(window, TRUE);
}
