import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

int _compareNames(String first, String second) {
  return first.toLowerCase().compareTo(second.toLowerCase());
}

List<T> orderByName<T>(List<T> records, String Function(T record) readName) {
  return List<T>.of(records)..sort(
    (T first, T second) => _compareNames(readName(first), readName(second)),
  );
}

List<Device> orderDevices(List<Device> devices, DeviceId thisDeviceId) {
  final List<Device> named = orderByName(
    devices,
    (Device device) => device.name,
  );
  return <Device>[
    ...named.where((Device device) => device.id == thisDeviceId),
    ...named.where((Device device) => device.id != thisDeviceId),
  ];
}
