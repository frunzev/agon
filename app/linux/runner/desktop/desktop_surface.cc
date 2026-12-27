#include "desktop_surface.h"

#include "desktop_problem.h"
#include "floating_window.h"
#include "round_button.h"

static const char kChannelName[] = "agent_orchestration/desktop_surface";
static const char kShowRoundButtonMethod[] = "showRoundButton";
static const char kHideRoundButtonMethod[] = "hideRoundButton";
static const char kAskForAccessMethod[] = "askForAccess";
static const char kButtonPicture[] = "button";
static const char kCursorPicture[] = "cursor";

struct _DesktopSurface {
  FlMethodChannel* channel;
  GtkWidget* round_button;
  AgonCursor* cursor;
};

static FlMethodResponse* show_round_button(DesktopSurface* surface,
                                           FlValue* pictures) {
  FlValue* button_picture = fl_value_lookup_string(pictures, kButtonPicture);
  FlValue* cursor_picture = fl_value_lookup_string(pictures, kCursorPicture);
  g_autoptr(GError) error = nullptr;
  gboolean has_pictures =
      floating_window_look_like(surface->round_button, button_picture,
                                &error) &&
      floating_window_look_like(agon_cursor_get_window(surface->cursor),
                                cursor_picture, &error);
  if (has_pictures) {
    round_button_show(surface->round_button);
  }
  return answer_done(has_pictures, error);
}

static FlMethodResponse* hide_round_button(DesktopSurface* surface) {
  gtk_widget_hide(surface->round_button);
  agon_cursor_hide(surface->cursor);
  return answer_nothing();
}

static FlMethodResponse* ask_for_access() {
  g_autoptr(GError) error = nullptr;
  return answer_done(require_x11(&error), error);
}

static FlMethodResponse* answer(DesktopSurface* surface,
                                FlMethodCall* method_call) {
  const gchar* method = fl_method_call_get_name(method_call);
  if (g_strcmp0(method, kShowRoundButtonMethod) == 0) {
    return show_round_button(surface, fl_method_call_get_args(method_call));
  }
  if (g_strcmp0(method, kHideRoundButtonMethod) == 0) {
    return hide_round_button(surface);
  }
  if (g_strcmp0(method, kAskForAccessMethod) == 0) {
    return ask_for_access();
  }
  return FL_METHOD_RESPONSE(fl_method_not_implemented_response_new());
}

static void method_call_cb(FlMethodChannel* channel,
                           FlMethodCall* method_call,
                           gpointer user_data) {
  DesktopSurface* surface = static_cast<DesktopSurface*>(user_data);
  g_autoptr(FlMethodResponse) response = answer(surface, method_call);
  respond(method_call, response);
}

DesktopSurface* desktop_surface_new(FlBinaryMessenger* messenger) {
  DesktopSurface* surface = g_new0(DesktopSurface, 1);
  surface->channel =
      desktop_channel_new(messenger, kChannelName, method_call_cb, surface);
  surface->round_button = round_button_new(surface->channel);
  surface->cursor = agon_cursor_new();
  return surface;
}

AgonCursor* desktop_surface_get_cursor(DesktopSurface* surface) {
  return surface->cursor;
}

gboolean desktop_surface_shows_round_button(DesktopSurface* surface) {
  return gtk_widget_get_visible(surface->round_button);
}

void desktop_surface_free(DesktopSurface* surface) {
  gtk_widget_destroy(surface->round_button);
  agon_cursor_free(surface->cursor);
  g_object_unref(surface->channel);
  g_free(surface);
}
