#include "desktop_problem.h"

#include <gdk/gdk.h>
#ifdef GDK_WINDOWING_X11
#include <gdk/gdkx.h>
#endif

static const char kProblemDomain[] = "agon-desktop";
static const char kErrorCode[] = "computer";
static const char kX11Problem[] =
    "Agon can control this computer only in an Xorg session. "
    "Choose Xorg when you log in";
static const char kUnexplainedProblem[] =
    "This computer did not let Agon do this";

void set_desktop_problem(GError** error, const gchar* explanation) {
  g_set_error_literal(error, g_quark_from_static_string(kProblemDomain), 0,
                      explanation);
}

gboolean require_x11(GError** error) {
#ifdef GDK_WINDOWING_X11
  if (GDK_IS_X11_DISPLAY(gdk_display_get_default())) {
    return TRUE;
  }
#endif
  set_desktop_problem(error, kX11Problem);
  return FALSE;
}

FlMethodResponse* answer_with(FlValue* value) {
  return FL_METHOD_RESPONSE(fl_method_success_response_new(value));
}

FlMethodResponse* answer_nothing() {
  return answer_with(nullptr);
}

FlMethodResponse* answer_problem(const GError* error) {
  const gchar* explanation =
      error == nullptr ? kUnexplainedProblem : error->message;
  return FL_METHOD_RESPONSE(
      fl_method_error_response_new(kErrorCode, explanation, nullptr));
}

FlMethodResponse* answer_done(gboolean is_done, const GError* error) {
  return is_done ? answer_nothing() : answer_problem(error);
}

void respond(FlMethodCall* method_call, FlMethodResponse* response) {
  g_autoptr(GError) error = nullptr;
  if (!fl_method_call_respond(method_call, response, &error)) {
    g_warning("could not answer %s: %s", fl_method_call_get_name(method_call),
              error->message);
  }
}

FlMethodChannel* desktop_channel_new(FlBinaryMessenger* messenger,
                                     const gchar* name,
                                     FlMethodChannelMethodCallHandler handler,
                                     gpointer user_data) {
  g_autoptr(FlStandardMethodCodec) codec = fl_standard_method_codec_new();
  FlMethodChannel* channel =
      fl_method_channel_new(messenger, name, FL_METHOD_CODEC(codec));
  fl_method_channel_set_method_call_handler(channel, handler, user_data,
                                            nullptr);
  return channel;
}
