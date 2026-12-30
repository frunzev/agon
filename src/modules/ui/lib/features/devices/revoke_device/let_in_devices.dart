import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

List<Device> listDevicesLetInBy({
  required DeviceId deviceId,
  required DeviceId thisDeviceId,
  required List<Device> devices,
}) {
  final Set<DeviceId> descent = <DeviceId>{deviceId};
  int knownCount = 0;
  while (knownCount < descent.length) {
    knownCount = descent.length;
    for (final Device device in devices) {
      if (descent.contains(device.approvedBy)) {
        descent.add(device.id);
      }
    }
  }

  return <Device>[
    for (final Device device in devices)
      if (descent.contains(device.id) &&
          device.id != deviceId &&
          device.id != thisDeviceId &&
          !device.revoked)
        device,
  ];
}
