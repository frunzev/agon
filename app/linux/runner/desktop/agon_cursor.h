#ifndef RUNNER_DESKTOP_AGON_CURSOR_H_
#define RUNNER_DESKTOP_AGON_CURSOR_H_

#include <gtk/gtk.h>

typedef struct _AgonCursor AgonCursor;

AgonCursor* agon_cursor_new();

GtkWidget* agon_cursor_get_window(AgonCursor* cursor);

void agon_cursor_move(AgonCursor* cursor, GdkPoint point_on_main_screen);

void agon_cursor_hide(AgonCursor* cursor);

void agon_cursor_free(AgonCursor* cursor);

#endif
