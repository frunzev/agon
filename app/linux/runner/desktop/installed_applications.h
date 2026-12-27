#ifndef RUNNER_DESKTOP_INSTALLED_APPLICATIONS_H_
#define RUNNER_DESKTOP_INSTALLED_APPLICATIONS_H_

#include <glib.h>

gboolean open_application(const gchar* name, GError** error);

#endif
