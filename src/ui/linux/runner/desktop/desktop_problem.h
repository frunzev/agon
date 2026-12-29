#ifndef RUNNER_DESKTOP_DESKTOP_PROBLEM_H_
#define RUNNER_DESKTOP_DESKTOP_PROBLEM_H_

#include <flutter_linux/flutter_linux.h>

void set_desktop_problem(GError** error, const gchar* explanation);

gboolean require_x11(GError** error);

FlMethodResponse* answer_with(FlValue* value);

FlMethodResponse* answer_nothing();

FlMethodResponse* answer_problem(const GError* error);

FlMethodResponse* answer_done(gboolean is_done, const GError* error);

void respond(FlMethodCall* method_call, FlMethodResponse* response);

FlMethodChannel* desktop_channel_new(FlBinaryMessenger* messenger,
                                     const gchar* name,
                                     FlMethodChannelMethodCallHandler handler,
                                     gpointer user_data);

#endif
