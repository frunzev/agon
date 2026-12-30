import 'dart:math';

import 'package:agent_orchestration/features/devices/revoke_device/let_in_devices.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_device_records.dart';
import '../../../support/random_inputs.dart';
import '../../../support/record_changes.dart';

const int _mostDevices = 9;

List<Device> _randomDescent(Random random) {
  final List<Device> records = <Device>[
    for (int count = 1 + random.nextInt(_mostDevices); count > 0; count -= 1)
      randomDeviceRecord(random, approvedBy: null),
  ];
  return <Device>[
    for (final Device device in records)
      if (random.nextInt(_mostDevices) == 0)
        device
      else
        device.asLetInBy(
          pickOne(random, records).id,
          id: device.id,
          name: device.name,
        ),
  ];
}

bool _leadsBackTo(DeviceId ancestorId, Device device, List<Device> devices) {
  final Set<DeviceId> visited = <DeviceId>{};
  DeviceId? approverId = device.approvedBy;
  while (approverId != null && visited.add(approverId)) {
    if (approverId == ancestorId) {
      return true;
    }
    final DeviceId currentId = approverId;
    approverId = devices
        .firstWhere((Device candidate) => candidate.id == currentId)
        .approvedBy;
  }
  return false;
}

void main() {
  test('test_list_devices_let_in_by_property_lists_the_whole_descent', () {
    final Random random = seededRandom(1830101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Device> devices = _randomDescent(random);
      final Device chosen = pickOne(random, devices);
      final Device thisDevice = pickOne(random, devices);

      final List<Device> letIn = listDevicesLetInBy(
        deviceId: chosen.id,
        thisDeviceId: thisDevice.id,
        devices: devices,
      );

      final List<Device> expected = <Device>[
        for (final Device device in devices)
          if (_leadsBackTo(chosen.id, device, devices) &&
              device.id != chosen.id &&
              device.id != thisDevice.id &&
              !device.revoked)
            device,
      ];
      expect(letIn, expected);
    }
  });
}
