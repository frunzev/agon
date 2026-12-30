import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/device_repository_rig.dart';

Map<DeviceId, DeviceRole> _readRoles(DeviceRig rig) {
  return <DeviceId, DeviceRole>{
    for (final Device device in rig.repository.listDevices())
      device.id: device.role,
  };
}

void main() {
  test('test_change_device_role_property_only_that_device_changes', () async {
    final Random random = seededRandom(76901);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DeviceRig rig = buildDeviceRig(random);
      final DeviceId changedId = DeviceId(
        addUnrevokedDeviceFromElsewhere(random, rig.node),
      );
      await rig.repository.load();
      final Map<DeviceId, DeviceRole> rolesBefore = _readRoles(rig);
      final DeviceRole role = pickOne(random, DeviceRole.values);

      final Device changed = await rig.repository.changeDeviceRole(
        changedId,
        role,
      );

      expect(changed.id, changedId);
      expect(changed.role, role);
      expect(rig.node.devices[changedId.value]!['role'], role.wireName);
      expect(_readRoles(rig), <DeviceId, DeviceRole>{
        ...rolesBefore,
        changedId: role,
      });
      expectRepositoryMirrorsNode(rig);
    }
  });
}
