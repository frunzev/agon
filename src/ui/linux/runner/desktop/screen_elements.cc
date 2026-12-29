#include "screen_elements.h"

#include <gtk/gtk.h>
#include <unistd.h>

#include "accessible_pointer.h"
#include "accessible_windows.h"
#include "desktop_problem.h"
#include "element_label.h"

static const int kDeepestElement = 100;
static const char kReadingProblem[] =
    "The app in front does not say what it shows. "
    "Turn accessibility on in the system settings";

static FlValue* describe_element(const std::string& application,
                                 const std::string& label,
                                 gboolean is_part_of_this_app,
                                 gboolean holds_secret) {
  FlValue* element = fl_value_new_map();
  fl_value_set_string_take(element, "application",
                           fl_value_new_string(application.c_str()));
  fl_value_set_string_take(element, "label",
                           fl_value_new_string(label.c_str()));
  fl_value_set_string_take(element, "isPartOfThisApp",
                           fl_value_new_bool(is_part_of_this_app));
  fl_value_set_string_take(element, "holdsSecret",
                           fl_value_new_bool(holds_secret));
  return element;
}

static FlValue* describe_this_app() {
  return describe_element(g_get_application_name(), "", TRUE, FALSE);
}

static gboolean may_hold_secret(AtspiAccessible* element) {
  AtspiRole role = atspi_accessible_get_role(element, nullptr);
  return role == ATSPI_ROLE_PASSWORD_TEXT || role == ATSPI_ROLE_TERMINAL ||
         role == ATSPI_ROLE_INVALID;
}

static FlValue* describe_other_app(const AccessibleWindow& owner,
                                   AtspiAccessible* element) {
  return describe_element(read_element_name(owner.application.get()),
                          read_element_label(element), FALSE,
                          may_hold_secret(element));
}

static gboolean is_this_app_in_front() {
  g_autoptr(GList) windows = gtk_window_list_toplevels();
  for (GList* window = windows; window != nullptr; window = window->next) {
    if (gtk_window_is_active(GTK_WINDOW(window->data))) {
      return TRUE;
    }
  }
  return FALSE;
}

static AccessiblePointer take_only_match(GArray* matches) {
  AccessiblePointer only_match;
  for (guint i = 0; i < matches->len; i += 1) {
    AccessiblePointer match(g_array_index(matches, AtspiAccessible*, i));
    if (matches->len == 1) {
      only_match = std::move(match);
    }
  }
  g_array_free(matches, TRUE);
  return only_match;
}

static AccessiblePointer find_focused_child(AtspiAccessible* window) {
  CollectionPointer collection(atspi_accessible_get_collection_iface(window));
  if (collection == nullptr) {
    return nullptr;
  }

  const AtspiStateType focused_state = ATSPI_STATE_FOCUSED;
  g_autoptr(GArray) states =
      g_array_new(FALSE, FALSE, sizeof(AtspiStateType));
  g_array_append_val(states, focused_state);
  AtspiStateSet* focused = atspi_state_set_new(states);
  AtspiMatchRule* rule = atspi_match_rule_new(
      focused, ATSPI_Collection_MATCH_ALL, nullptr, ATSPI_Collection_MATCH_ALL,
      nullptr, ATSPI_Collection_MATCH_ALL, nullptr, ATSPI_Collection_MATCH_ALL,
      FALSE);
  GArray* matches = atspi_collection_get_matches(
      collection.get(), rule, ATSPI_Collection_SORT_ORDER_CANONICAL, 0, FALSE,
      nullptr);
  g_object_unref(rule);
  g_object_unref(focused);
  return matches == nullptr ? nullptr : take_only_match(matches);
}

static gboolean shows_another_process(AtspiAccessible* element) {
  AccessiblePointer child(
      atspi_accessible_get_child_at_index(element, 0, nullptr));
  return child != nullptr &&
         atspi_accessible_get_process_id(child.get(), nullptr) !=
             atspi_accessible_get_process_id(element, nullptr);
}

static AccessiblePointer find_child_at(AtspiAccessible* parent,
                                       GdkPoint device_pixel) {
  ComponentPointer component(atspi_accessible_get_component_iface(parent));
  if (component == nullptr) {
    return nullptr;
  }
  return AccessiblePointer(atspi_component_get_accessible_at_point(
      component.get(), device_pixel.x, device_pixel.y, ATSPI_COORD_TYPE_SCREEN,
      nullptr));
}

static AccessiblePointer find_innermost_child_at(AtspiAccessible* window,
                                                 GdkPoint device_pixel) {
  AccessiblePointer innermost(ATSPI_ACCESSIBLE(g_object_ref(window)));
  for (int depth = 0; depth < kDeepestElement; depth += 1) {
    AccessiblePointer child = find_child_at(innermost.get(), device_pixel);
    if (child == nullptr || child == innermost) {
      break;
    }
    innermost = std::move(child);
  }
  return innermost;
}

FlValue* read_focused_element(GError** error) {
  if (is_this_app_in_front()) {
    return describe_this_app();
  }

  AccessibleWindow front = find_window_in_front();
  if (front.window == nullptr) {
    set_desktop_problem(error, kReadingProblem);
    return nullptr;
  }

  AccessiblePointer focused = find_focused_child(front.window.get());
  if (focused == nullptr || shows_another_process(focused.get())) {
    set_desktop_problem(error, kReadingProblem);
    return nullptr;
  }
  return describe_other_app(front, focused.get());
}

FlValue* find_element_at(GdkPoint device_pixel, GError** error) {
  ScreenWindow screen_window;
  if (!find_window_that_gets_click(device_pixel, &screen_window, error)) {
    return nullptr;
  }
  if (screen_window.process_id == static_cast<guint>(getpid())) {
    return describe_this_app();
  }

  AccessibleWindow owner = find_accessible_window(screen_window);
  if (owner.window == nullptr) {
    set_desktop_problem(error, kReadingProblem);
    return nullptr;
  }

  AccessiblePointer element =
      find_innermost_child_at(owner.window.get(), device_pixel);
  return describe_other_app(owner, element.get());
}
