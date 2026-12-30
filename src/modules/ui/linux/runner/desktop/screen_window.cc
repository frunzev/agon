#include "screen_window.h"

#include "desktop_problem.h"

#include <X11/Xatom.h>
#include <X11/Xlib.h>
#include <gdk/gdkx.h>

static const char kProcessProperty[] = "_NET_WM_PID";
static const char kActiveWindowProperty[] = "_NET_ACTIVE_WINDOW";
static const char kUnknownOwnerProblem[] =
    "The window at this place does not say which app it belongs to";

static Window window_in_front = None;

static unsigned long read_number(Display* display,
                                 Window window,
                                 const char* name,
                                 Atom number_type) {
  Atom property = XInternAtom(display, name, False);
  Atom type = None;
  int format = 0;
  unsigned long count = 0;
  unsigned long remaining_bytes = 0;
  unsigned char* content = nullptr;
  XGetWindowProperty(display, window, property, 0, 1, False, number_type,
                     &type, &format, &count, &remaining_bytes, &content);
  if (content == nullptr) {
    return 0;
  }

  unsigned long number =
      count == 0 ? 0 : *reinterpret_cast<unsigned long*>(content);
  XFree(content);
  return number;
}

static GdkRectangle read_frame(Display* display, Window window) {
  XWindowAttributes attributes = {};
  XGetWindowAttributes(display, window, &attributes);

  int left = 0;
  int top = 0;
  Window child = None;
  XTranslateCoordinates(display, window, attributes.root, 0, 0, &left, &top,
                        &child);
  return {left, top, attributes.width, attributes.height};
}

static void search_windows(Display* display,
                           GdkPoint device_pixel,
                           ScreenWindow* found_window) {
  Window root = DefaultRootWindow(display);
  Window outer = root;
  Window inner = None;
  int inner_x = 0;
  int inner_y = 0;
  XTranslateCoordinates(display, root, outer, device_pixel.x, device_pixel.y,
                        &inner_x, &inner_y, &inner);

  while (inner != None) {
    guint process_id = static_cast<guint>(
        read_number(display, inner, kProcessProperty, XA_CARDINAL));
    if (process_id != 0) {
      found_window->process_id = process_id;
      found_window->frame = read_frame(display, inner);
    }

    outer = inner;
    inner = None;
    XTranslateCoordinates(display, root, outer, device_pixel.x, device_pixel.y,
                          &inner_x, &inner_y, &inner);
  }
}

gboolean find_window_that_gets_click(GdkPoint device_pixel,
                                     ScreenWindow* found_window,
                                     GError** error) {
  GdkDisplay* gdk_display = gdk_display_get_default();
  *found_window = {};

  gdk_x11_display_error_trap_push(gdk_display);
  search_windows(GDK_DISPLAY_XDISPLAY(gdk_display), device_pixel,
                 found_window);
  int problem = gdk_x11_display_error_trap_pop(gdk_display);

  if (problem != Success || found_window->process_id == 0) {
    set_desktop_problem(error, kUnknownOwnerProblem);
    return FALSE;
  }
  return TRUE;
}

void remember_window_in_front() {
  Display* display = GDK_DISPLAY_XDISPLAY(gdk_display_get_default());
  window_in_front = read_number(display, DefaultRootWindow(display),
                                kActiveWindowProperty, XA_WINDOW);
}

void bring_remembered_window_back() {
  if (window_in_front == None) {
    return;
  }

  g_autoptr(GdkWindow) window = gdk_x11_window_foreign_new_for_display(
      gdk_display_get_default(), window_in_front);
  if (window != nullptr) {
    gdk_window_focus(window, GDK_CURRENT_TIME);
  }
}
