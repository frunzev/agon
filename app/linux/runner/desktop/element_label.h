#ifndef RUNNER_DESKTOP_ELEMENT_LABEL_H_
#define RUNNER_DESKTOP_ELEMENT_LABEL_H_

#include <atspi/atspi.h>

#include <string>

std::string read_element_name(AtspiAccessible* element);

std::string read_element_label(AtspiAccessible* element);

gboolean has_element_state(AtspiAccessible* element, AtspiStateType state);

#endif
