#include "accessible_windows.h"

#include <unistd.h>

#include <cstdlib>
#include <vector>

#include "element_label.h"

static const int kMostFrameDifference = 256;

static std::vector<AccessiblePointer> list_children(AtspiAccessible* parent) {
  std::vector<AccessiblePointer> children;
  int count = atspi_accessible_get_child_count(parent, nullptr);
  for (int i = 0; i < count; i += 1) {
    AccessiblePointer child(
        atspi_accessible_get_child_at_index(parent, i, nullptr));
    if (child != nullptr) {
      children.push_back(std::move(child));
    }
  }
  return children;
}

static std::vector<AccessiblePointer> list_other_applications() {
  AccessiblePointer desktop(atspi_get_desktop(0));
  std::vector<AccessiblePointer> other_applications;
  for (AccessiblePointer& application : list_children(desktop.get())) {
    pid_t process_id = static_cast<pid_t>(
        atspi_accessible_get_process_id(application.get(), nullptr));
    if (process_id != getpid()) {
      other_applications.push_back(std::move(application));
    }
  }
  return other_applications;
}

static int measure_frame_difference(AtspiAccessible* window,
                                    const GdkRectangle& frame) {
  ComponentPointer component(atspi_accessible_get_component_iface(window));
  if (component == nullptr) {
    return kMostFrameDifference;
  }
  AtspiRect* extents = atspi_component_get_extents(
      component.get(), ATSPI_COORD_TYPE_SCREEN, nullptr);
  if (extents == nullptr) {
    return kMostFrameDifference;
  }

  int difference = std::abs(extents->x - frame.x) +
                   std::abs(extents->y - frame.y) +
                   std::abs(extents->width - frame.width) +
                   std::abs(extents->height - frame.height);
  g_free(extents);
  return difference;
}

AccessibleWindow find_window_in_front() {
  for (AccessiblePointer& application : list_other_applications()) {
    for (AccessiblePointer& window : list_children(application.get())) {
      if (has_element_state(window.get(), ATSPI_STATE_ACTIVE)) {
        return {std::move(application), std::move(window)};
      }
    }
  }
  return {};
}

AccessibleWindow find_accessible_window(const ScreenWindow& screen_window) {
  AccessibleWindow nearest;
  int smallest_difference = kMostFrameDifference;
  for (AccessiblePointer& application : list_other_applications()) {
    guint process_id =
        atspi_accessible_get_process_id(application.get(), nullptr);
    if (process_id != screen_window.process_id) {
      continue;
    }

    for (AccessiblePointer& window : list_children(application.get())) {
      int difference =
          measure_frame_difference(window.get(), screen_window.frame);
      if (difference < smallest_difference) {
        smallest_difference = difference;
        nearest.window = std::move(window);
      }
    }
    nearest.application = std::move(application);
  }
  return nearest;
}
