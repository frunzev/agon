#include "computer_channel.h"

#include <atspi/atspi.h>

#include "computer_input.h"
#include "desktop_problem.h"
#include "installed_applications.h"
#include "key_press.h"
#include "main_screen.h"
#include "screen_elements.h"
#include "screen_picture.h"
#include "screen_window.h"

typedef FlMethodResponse* (*ComputerStep)(AgonCursor* cursor,
                                          FlValue* arguments);

struct NamedComputerStep {
  const char* name;
  ComputerStep carry_out;
};

static const char kChannelName[] = "agent_orchestration/computer";
static const int kAccessibilityReady = 1;
static const char kAccessibilityProblem[] =
    "The accessibility service of this computer does not answer";

static gboolean prepare_computer(GError** error) {
  if (!require_x11(error)) {
    return FALSE;
  }
  if (atspi_init() > kAccessibilityReady) {
    set_desktop_problem(error, kAccessibilityProblem);
    return FALSE;
  }
  return TRUE;
}

static GdkPoint read_point(FlValue* arguments) {
  int64_t x = fl_value_get_int(fl_value_lookup_string(arguments, "x"));
  int64_t y = fl_value_get_int(fl_value_lookup_string(arguments, "y"));
  return {static_cast<gint>(x), static_cast<gint>(y)};
}

static const gchar* read_text(FlValue* arguments, const gchar* name) {
  return fl_value_get_string(fl_value_lookup_string(arguments, name));
}

static GdkPoint read_device_pixel(FlValue* arguments) {
  return find_device_pixel(find_logical_point(read_point(arguments)));
}

static FlMethodResponse* answer_reading(FlValue* reading,
                                        const GError* error) {
  g_autoptr(FlValue) owned_reading = reading;
  return owned_reading == nullptr ? answer_problem(error)
                                  : answer_with(owned_reading);
}

static FlMethodResponse* take_picture(AgonCursor* cursor, FlValue* arguments) {
  g_autoptr(GError) error = nullptr;
  FlValue* picture = take_screen_picture(&error);
  return answer_reading(picture, error);
}

static FlMethodResponse* read_focus(AgonCursor* cursor, FlValue* arguments) {
  remember_window_in_front();
  g_autoptr(GError) error = nullptr;
  FlValue* element = read_focused_element(&error);
  return answer_reading(element, error);
}

static FlMethodResponse* bring_application_back(AgonCursor* cursor,
                                                FlValue* arguments) {
  bring_remembered_window_back();
  return answer_nothing();
}

static FlMethodResponse* find_element(AgonCursor* cursor, FlValue* arguments) {
  g_autoptr(GError) error = nullptr;
  FlValue* element = find_element_at(read_device_pixel(arguments), &error);
  return answer_reading(element, error);
}

static FlMethodResponse* open_named_application(AgonCursor* cursor,
                                                FlValue* arguments) {
  g_autoptr(GError) error = nullptr;
  gboolean is_open = open_application(read_text(arguments, "name"), &error);
  return answer_done(is_open, error);
}

static FlMethodResponse* move_pointer(AgonCursor* cursor, FlValue* arguments) {
  agon_cursor_move(cursor, read_point(arguments));
  return answer_nothing();
}

static FlMethodResponse* click(AgonCursor* cursor, FlValue* arguments) {
  agon_cursor_move(cursor, read_point(arguments));
  g_autoptr(GError) error = nullptr;
  gboolean is_clicked = click_at(read_device_pixel(arguments), &error);
  return answer_done(is_clicked, error);
}

static FlMethodResponse* type_words(AgonCursor* cursor, FlValue* arguments) {
  g_autoptr(GError) error = nullptr;
  gboolean is_typed = type_text(read_text(arguments, "text"), &error);
  return answer_done(is_typed, error);
}

static FlMethodResponse* press_named_keys(AgonCursor* cursor,
                                          FlValue* arguments) {
  FlValue* keys = fl_value_lookup_string(arguments, "keys");
  std::vector<std::string> names;
  for (size_t i = 0; i < fl_value_get_length(keys); i += 1) {
    names.push_back(fl_value_get_string(fl_value_get_list_value(keys, i)));
  }

  g_autoptr(GError) error = nullptr;
  gboolean is_pressed = press_keys(names, &error);
  return answer_done(is_pressed, error);
}

static FlMethodResponse* scroll(AgonCursor* cursor, FlValue* arguments) {
  FlValue* lines = fl_value_lookup_string(arguments, "lines");
  g_autoptr(GError) error = nullptr;
  gboolean is_scrolled =
      scroll_at(read_device_pixel(arguments),
                static_cast<int>(fl_value_get_int(lines)), &error);
  return answer_done(is_scrolled, error);
}

static const NamedComputerStep kSteps[] = {
    {"takePicture", take_picture},
    {"readFocusedElement", read_focus},
    {"bringFormerApplicationToFront", bring_application_back},
    {"findElementAt", find_element},
    {"openApplication", open_named_application},
    {"movePointer", move_pointer},
    {"click", click},
    {"typeText", type_words},
    {"pressKeys", press_named_keys},
    {"scroll", scroll},
};

static FlMethodResponse* answer(AgonCursor* cursor,
                                FlMethodCall* method_call) {
  g_autoptr(GError) error = nullptr;
  if (!prepare_computer(&error)) {
    return answer_problem(error);
  }

  const gchar* method = fl_method_call_get_name(method_call);
  for (const NamedComputerStep& step : kSteps) {
    if (g_strcmp0(method, step.name) == 0) {
      return step.carry_out(cursor, fl_method_call_get_args(method_call));
    }
  }
  return FL_METHOD_RESPONSE(fl_method_not_implemented_response_new());
}

static void method_call_cb(FlMethodChannel* channel,
                           FlMethodCall* method_call,
                           gpointer user_data) {
  AgonCursor* cursor = static_cast<AgonCursor*>(user_data);
  g_autoptr(FlMethodResponse) response = answer(cursor, method_call);
  respond(method_call, response);
}

FlMethodChannel* computer_channel_new(FlBinaryMessenger* messenger,
                                      AgonCursor* cursor) {
  return desktop_channel_new(messenger, kChannelName, method_call_cb, cursor);
}
