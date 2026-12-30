#include "window_channel.h"

#include "desktop_problem.h"
#include "floating_window.h"
#include "round_button.h"

static const char kChannelName[] = "agent_orchestration/windows";
static const char kShowAsPopupMethod[] = "showAsPopup";
static const char kShowMainWindowMethod[] = "showMainWindow";
static const char kWindowArgument[] = "window";
static const char kUnknownWindowProblem[] =
    "No open window matches this address";

static GtkWindow* find_window(FlValue* arguments) {
  FlValue* address = fl_value_lookup_string(arguments, kWindowArgument);
  gpointer asked_window =
      reinterpret_cast<gpointer>(fl_value_get_int(address));

  g_autoptr(GList) windows = gtk_window_list_toplevels();
  GList* found = g_list_find(windows, asked_window);
  return found == nullptr ? nullptr : GTK_WINDOW(found->data);
}

static FlMethodResponse* show_as_popup(FlValue* arguments) {
  GtkWindow* window = find_window(arguments);
  if (window == nullptr) {
    g_autoptr(GError) error = nullptr;
    set_desktop_problem(&error, kUnknownWindowProblem);
    return answer_problem(error);
  }

  keep_window_over_other_apps(window);
  place_below_round_button(window);
  return answer_nothing();
}

static FlMethodResponse* answer(GtkWindow* main_window,
                                FlMethodCall* method_call) {
  const gchar* method = fl_method_call_get_name(method_call);
  if (g_strcmp0(method, kShowAsPopupMethod) == 0) {
    return show_as_popup(fl_method_call_get_args(method_call));
  }
  if (g_strcmp0(method, kShowMainWindowMethod) == 0) {
    gtk_window_present(main_window);
    return answer_nothing();
  }
  return FL_METHOD_RESPONSE(fl_method_not_implemented_response_new());
}

static void method_call_cb(FlMethodChannel* channel,
                           FlMethodCall* method_call,
                           gpointer user_data) {
  g_autoptr(FlMethodResponse) response =
      answer(GTK_WINDOW(user_data), method_call);
  respond(method_call, response);
}

FlMethodChannel* window_channel_new(FlBinaryMessenger* messenger,
                                    GtkWindow* main_window) {
  return desktop_channel_new(messenger, kChannelName, method_call_cb,
                             main_window);
}
