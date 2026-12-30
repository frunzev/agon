import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';

Device? findRevokedSaver(Task job, List<Device> devices) {
  for (final Device device in devices) {
    if (device.revoked && device.id == job.savedBy) {
      return device;
    }
  }
  return null;
}

List<Task> listJobsSavedBy(Set<DeviceId> deviceIds, List<Task> jobs) {
  return <Task>[
    for (final Task job in jobs)
      if (deviceIds.contains(job.savedBy)) job,
  ];
}
