#include "installed_applications.h"

#include <gdk/gdk.h>
#include <gio/gio.h>

#include <string>

#include "desktop_problem.h"

static std::string fold_case(const gchar* text) {
  g_autofree gchar* folded = g_utf8_casefold(text, -1);
  return folded;
}

static GAppInfo* find_application(GList* applications, const gchar* name) {
  std::string wanted_name = fold_case(name);
  std::string wanted_ending = " " + wanted_name;
  GAppInfo* same_ending = nullptr;
  for (GList* entry = applications; entry != nullptr; entry = entry->next) {
    GAppInfo* application = G_APP_INFO(entry->data);
    std::string shown_name =
        fold_case(g_app_info_get_display_name(application));
    if (shown_name == wanted_name) {
      return application;
    }
    if (g_str_has_suffix(shown_name.c_str(), wanted_ending.c_str())) {
      same_ending = application;
    }
  }
  return same_ending;
}

gboolean open_application(const gchar* name, GError** error) {
  g_autolist(GAppInfo) applications = g_app_info_get_all();
  GAppInfo* application = find_application(applications, name);
  if (application == nullptr) {
    std::string problem =
        "There is no app " + std::string(name) + " on this computer";
    set_desktop_problem(error, problem.c_str());
    return FALSE;
  }

  g_autoptr(GdkAppLaunchContext) context =
      gdk_display_get_app_launch_context(gdk_display_get_default());
  return g_app_info_launch(application, nullptr,
                           G_APP_LAUNCH_CONTEXT(context), error);
}
