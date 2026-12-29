#include "screen_picture.h"

#include <gdk/gdk.h>

#include "desktop_problem.h"
#include "main_screen.h"

static const char kPictureType[] = "png";
static const char kPictureProblem[] =
    "The picture of the screen cannot be made";

FlValue* take_screen_picture(GError** error) {
  GdkRectangle screen = find_main_screen();
  g_autoptr(GdkPixbuf) device_pixels =
      gdk_pixbuf_get_from_window(gdk_get_default_root_window(), screen.x,
                                 screen.y, screen.width, screen.height);
  if (device_pixels == nullptr) {
    set_desktop_problem(error, kPictureProblem);
    return nullptr;
  }

  g_autoptr(GdkPixbuf) picture = gdk_pixbuf_scale_simple(
      device_pixels, screen.width, screen.height, GDK_INTERP_BILINEAR);
  g_autofree gchar* content = nullptr;
  gsize length = 0;
  if (!gdk_pixbuf_save_to_buffer(picture, &content, &length, kPictureType,
                                 error, nullptr)) {
    return nullptr;
  }
  return fl_value_new_uint8_list(reinterpret_cast<const uint8_t*>(content),
                                 length);
}
