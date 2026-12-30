import 'package:agent_orchestration/shared/data/models/device.dart';

bool roleRunsTasks(DeviceRole role) {
  switch (role) {
    case DeviceRole.client:
      return false;
    case DeviceRole.runner:
    case DeviceRole.clientAndRunner:
      return true;
  }
}

bool canDeviceKeepServerBackup(Device device) {
  final bool isComputer = device.kind == DeviceKind.computer;
  return isComputer && device.role != DeviceRole.runner && !device.revoked;
}

bool roleShowsOnlyRunnerStatus(DeviceRole role) {
  return role == DeviceRole.runner;
}
