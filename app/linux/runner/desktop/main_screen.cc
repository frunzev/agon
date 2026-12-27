#include "main_screen.h"

static GdkMonitor* find_main_monitor() {
  GdkDisplay* display = gdk_display_get_default();
  GdkMonitor* primary = gdk_display_get_primary_monitor(display);
  return primary == nullptr ? gdk_display_get_monitor(display, 0) : primary;
}

GdkRectangle find_main_screen() {
  GdkRectangle screen;
  gdk_monitor_get_geometry(find_main_monitor(), &screen);
  return screen;
}

GdkRectangle find_free_area_of_main_screen() {
  GdkRectangle free_area;
  gdk_monitor_get_workarea(find_main_monitor(), &free_area);
  return free_area;
}

GdkPoint find_logical_point(GdkPoint point_on_main_screen) {
  GdkRectangle screen = find_main_screen();
  return {screen.x + point_on_main_screen.x,
          screen.y + point_on_main_screen.y};
}

GdkPoint find_device_pixel(GdkPoint logical_point) {
  int scale = gdk_monitor_get_scale_factor(find_main_monitor());
  return {logical_point.x * scale, logical_point.y * scale};
}
