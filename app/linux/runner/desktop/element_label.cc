#include "element_label.h"

#include <algorithm>
#include <vector>

#include "accessible_pointer.h"

static const AtspiRole kOuterRoles[] = {
    ATSPI_ROLE_APPLICATION, ATSPI_ROLE_DIALOG,       ATSPI_ROLE_FRAME,
    ATSPI_ROLE_WINDOW,      ATSPI_ROLE_DOCUMENT_WEB, ATSPI_ROLE_SCROLL_PANE,
};
static const int kMostLabelledParents = 4;

static std::string take_line(gchar* text) {
  if (text == nullptr) {
    return "";
  }

  std::string line(text);
  g_free(text);
  std::replace(line.begin(), line.end(), '\n', ' ');
  return line;
}

static bool is_outer_role(AtspiRole role) {
  return std::find(std::begin(kOuterRoles), std::end(kOuterRoles), role) !=
         std::end(kOuterRoles);
}

static std::string read_own_line(AtspiAccessible* element) {
  std::string name = read_element_name(element);
  if (!name.empty()) {
    return name;
  }
  return take_line(atspi_accessible_get_description(element, nullptr));
}

std::string read_element_name(AtspiAccessible* element) {
  return take_line(atspi_accessible_get_name(element, nullptr));
}

std::string read_element_label(AtspiAccessible* element) {
  std::vector<std::string> lines;
  AccessiblePointer current(ATSPI_ACCESSIBLE(g_object_ref(element)));
  for (int i = 0; i <= kMostLabelledParents && current != nullptr; i += 1) {
    if (is_outer_role(atspi_accessible_get_role(current.get(), nullptr))) {
      break;
    }
    if (has_element_state(current.get(), ATSPI_STATE_EDITABLE)) {
      lines.clear();
    }
    lines.push_back(read_own_line(current.get()));
    current.reset(atspi_accessible_get_parent(current.get(), nullptr));
  }

  std::string label = lines.empty() ? "" : lines.front();
  for (size_t i = 1; i < lines.size(); i += 1) {
    if (!lines[i].empty()) {
      label += "\n" + lines[i];
    }
  }
  return label;
}

gboolean has_element_state(AtspiAccessible* element, AtspiStateType state) {
  AtspiStateSet* states = atspi_accessible_get_state_set(element);
  if (states == nullptr) {
    return FALSE;
  }

  gboolean has_state = atspi_state_set_contains(states, state);
  g_object_unref(states);
  return has_state;
}
