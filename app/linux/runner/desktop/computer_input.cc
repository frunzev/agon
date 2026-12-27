#include "computer_input.h"

#include <atspi/atspi.h>

#include <cstdlib>

#include "main_screen.h"

static const char kLeftClick[] = "b1c";
static const char kScrollUp[] = "b4c";
static const char kScrollDown[] = "b5c";
static const char kMovePointer[] = "abs";

static GdkPoint find_pointer_of_user() {
  GdkDisplay* display = gdk_display_get_default();
  GdkSeat* seat = gdk_display_get_default_seat(display);
  int x = 0;
  int y = 0;
  gdk_device_get_position(gdk_seat_get_pointer(seat), nullptr, &x, &y);
  return find_device_pixel({x, y});
}

static gboolean press_mouse(GdkPoint device_pixel,
                            const gchar* press,
                            int times,
                            GError** error) {
  GdkPoint pointer_of_user = find_pointer_of_user();
  gboolean is_done = TRUE;
  for (int i = 0; i < times && is_done; i += 1) {
    is_done = atspi_generate_mouse_event(device_pixel.x, device_pixel.y, press,
                                         error);
  }

  atspi_generate_mouse_event(pointer_of_user.x, pointer_of_user.y,
                             kMovePointer, nullptr);
  return is_done;
}

gboolean click_at(GdkPoint device_pixel, GError** error) {
  return press_mouse(device_pixel, kLeftClick, 1, error);
}

gboolean scroll_at(GdkPoint device_pixel, int lines, GError** error) {
  const gchar* direction = lines > 0 ? kScrollDown : kScrollUp;
  return press_mouse(device_pixel, direction, std::abs(lines), error);
}

gboolean type_text(const gchar* text, GError** error) {
  return atspi_generate_keyboard_event(0, text, ATSPI_KEY_STRING, error);
}
