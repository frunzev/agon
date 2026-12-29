#include "agon_cursor.h"

#include "floating_window.h"
#include "main_screen.h"

static const guint kShownSeconds = 3;

struct _AgonCursor {
  GtkWidget* window;
  guint hiding;
};

static void let_clicks_through(GtkWidget* window) {
  cairo_region_t* nothing = cairo_region_create();
  gtk_widget_input_shape_combine_region(window, nothing);
  cairo_region_destroy(nothing);
}

static void stop_hiding(AgonCursor* cursor) {
  if (cursor->hiding != 0) {
    g_source_remove(cursor->hiding);
    cursor->hiding = 0;
  }
}

static gboolean hide_cb(gpointer user_data) {
  AgonCursor* cursor = static_cast<AgonCursor*>(user_data);
  cursor->hiding = 0;
  gtk_widget_hide(cursor->window);
  return G_SOURCE_REMOVE;
}

AgonCursor* agon_cursor_new() {
  AgonCursor* cursor = g_new0(AgonCursor, 1);
  cursor->window = floating_window_new(GTK_WINDOW_POPUP);
  let_clicks_through(cursor->window);
  return cursor;
}

GtkWidget* agon_cursor_get_window(AgonCursor* cursor) {
  return cursor->window;
}

void agon_cursor_move(AgonCursor* cursor, GdkPoint point_on_main_screen) {
  GdkPoint place = find_logical_point(point_on_main_screen);
  gtk_window_move(GTK_WINDOW(cursor->window), place.x, place.y);
  gtk_widget_show(cursor->window);

  stop_hiding(cursor);
  cursor->hiding = g_timeout_add_seconds(kShownSeconds, hide_cb, cursor);
}

void agon_cursor_hide(AgonCursor* cursor) {
  stop_hiding(cursor);
  gtk_widget_hide(cursor->window);
}

void agon_cursor_free(AgonCursor* cursor) {
  stop_hiding(cursor);
  gtk_widget_destroy(cursor->window);
  g_free(cursor);
}
