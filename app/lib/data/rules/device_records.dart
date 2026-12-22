import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

const String _deviceKind = 'device';

Device findDeviceById(List<Device> devices, DeviceId deviceId) {
  return findRecord(
    devices,
    matches: (Device device) => device.id == deviceId,
    kind: _deviceKind,
    identifier: deviceId.value,
  );
}
