#include "key_press.h"

#include <atspi/atspi.h>
#include <gdk/gdkkeysyms.h>

#include <map>

#include "desktop_problem.h"

static const std::map<std::string, guint> kModifiers = {
    {"command", GDK_KEY_Super_L},
    {"control", GDK_KEY_Control_L},
    {"option", GDK_KEY_Alt_L},
    {"shift", GDK_KEY_Shift_L},
};
static const std::map<std::string, guint> kNamedKeys = {
    {"enter", GDK_KEY_Return},      {"tab", GDK_KEY_Tab},
    {"escape", GDK_KEY_Escape},     {"space", GDK_KEY_space},
    {"backspace", GDK_KEY_BackSpace}, {"delete", GDK_KEY_Delete},
    {"up", GDK_KEY_Up},             {"down", GDK_KEY_Down},
    {"left", GDK_KEY_Left},         {"right", GDK_KEY_Right},
    {"home", GDK_KEY_Home},         {"end", GDK_KEY_End},
    {"page_up", GDK_KEY_Page_Up},   {"page_down", GDK_KEY_Page_Down},
};

static guint find_key_symbol(const std::string& name) {
  auto modifier = kModifiers.find(name);
  if (modifier != kModifiers.end()) {
    return modifier->second;
  }
  auto named_key = kNamedKeys.find(name);
  if (named_key != kNamedKeys.end()) {
    return named_key->second;
  }
  return gdk_keyval_from_name(name.c_str());
}

static guint find_key_code(const std::string& name) {
  GdkKeymap* keymap = gdk_keymap_get_for_display(gdk_display_get_default());
  g_autofree GdkKeymapKey* keys = nullptr;
  gint count = 0;
  gboolean is_on_keyboard = gdk_keymap_get_entries_for_keyval(
      keymap, find_key_symbol(name), &keys, &count);
  return is_on_keyboard ? keys[0].keycode : 0;
}

static gboolean find_key_codes(const std::vector<std::string>& names,
                               std::vector<guint>* key_codes,
                               GError** error) {
  for (const std::string& name : names) {
    guint key_code = find_key_code(name);
    if (key_code == 0) {
      std::string problem = "There is no key " + name + " on this keyboard";
      set_desktop_problem(error, problem.c_str());
      return FALSE;
    }

    bool is_modifier = kModifiers.count(name) == 1;
    key_codes->insert(is_modifier ? key_codes->begin() : key_codes->end(),
                      key_code);
  }
  return TRUE;
}

gboolean press_keys(const std::vector<std::string>& names, GError** error) {
  std::vector<guint> key_codes;
  if (!find_key_codes(names, &key_codes, error)) {
    return FALSE;
  }

  size_t pressed_count = 0;
  while (pressed_count < key_codes.size() &&
         atspi_generate_keyboard_event(key_codes[pressed_count], nullptr,
                                       ATSPI_KEY_PRESS, error)) {
    pressed_count += 1;
  }

  gboolean are_all_released = TRUE;
  for (size_t i = pressed_count; i > 0; i -= 1) {
    are_all_released &= atspi_generate_keyboard_event(
        key_codes[i - 1], nullptr, ATSPI_KEY_RELEASE, nullptr);
  }
  return pressed_count == key_codes.size() && are_all_released;
}
