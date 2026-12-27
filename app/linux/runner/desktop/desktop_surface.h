#ifndef RUNNER_DESKTOP_DESKTOP_SURFACE_H_
#define RUNNER_DESKTOP_DESKTOP_SURFACE_H_

#include <flutter_linux/flutter_linux.h>

#include "agon_cursor.h"

typedef struct _DesktopSurface DesktopSurface;

DesktopSurface* desktop_surface_new(FlBinaryMessenger* messenger);

AgonCursor* desktop_surface_get_cursor(DesktopSurface* surface);

gboolean desktop_surface_shows_round_button(DesktopSurface* surface);

void desktop_surface_free(DesktopSurface* surface);

#endif
