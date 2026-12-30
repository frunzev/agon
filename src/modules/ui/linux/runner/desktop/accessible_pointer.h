#ifndef RUNNER_DESKTOP_ACCESSIBLE_POINTER_H_
#define RUNNER_DESKTOP_ACCESSIBLE_POINTER_H_

#include <atspi/atspi.h>

#include <memory>

struct ObjectRelease {
  void operator()(gpointer object) const { g_object_unref(object); }
};

using AccessiblePointer = std::unique_ptr<AtspiAccessible, ObjectRelease>;
using ComponentPointer = std::unique_ptr<AtspiComponent, ObjectRelease>;
using CollectionPointer = std::unique_ptr<AtspiCollection, ObjectRelease>;

#endif
