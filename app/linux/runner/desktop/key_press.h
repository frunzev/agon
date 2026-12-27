#ifndef RUNNER_DESKTOP_KEY_PRESS_H_
#define RUNNER_DESKTOP_KEY_PRESS_H_

#include <gdk/gdk.h>

#include <string>
#include <vector>

gboolean press_keys(const std::vector<std::string>& names, GError** error);

#endif
