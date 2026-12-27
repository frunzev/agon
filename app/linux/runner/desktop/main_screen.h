#ifndef RUNNER_DESKTOP_MAIN_SCREEN_H_
#define RUNNER_DESKTOP_MAIN_SCREEN_H_

#include <gdk/gdk.h>

GdkRectangle find_main_screen();

GdkRectangle find_free_area_of_main_screen();

GdkPoint find_logical_point(GdkPoint point_on_main_screen);

GdkPoint find_device_pixel(GdkPoint logical_point);

#endif
