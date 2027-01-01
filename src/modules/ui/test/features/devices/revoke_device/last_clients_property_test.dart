import 'dart:math';

import 'package:agent_orchestration/features/devices/revoke_device/last_clients.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_device_records.dart';
import '../../../support/random_inputs.dart';
import '../../../support/sample_scopes.dart';

bool _opens(Device device, WorkspaceId workspaceId) {
  return !device.revoked &&
      device.role != DeviceRole.runner &&
      device.workspacesNamedByServer.contains(workspaceId);
}

void main() {
  test('test_list_workspaces_only_opened_by_property_no_other_opens_them', () {
    final Random random = seededRandom(181401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Device> devices = <Device>[
        ...randomDeviceRecords(random),
        randomDeviceRecord(random, approvedBy: null),
      ]..shuffle(random);
      final List<Device> leaving = <Device>[
        for (final Device device in devices)
          if (random.nextBool()) device,
      ];
      final List<Device> staying = <Device>[
        for (final Device device in devices)
          if (!leaving.contains(device)) device,
      ];

      final List<WorkspaceId> lost = listWorkspacesOnlyOpenedBy(
        leaving: leaving,
        devices: devices,
      );

      expect(lost.toSet(), hasLength(lost.length));
      for (final WorkspaceId workspaceId in sampleWorkspaceIds) {
        expect(
          lost.contains(workspaceId),
          leaving.any((Device device) => _opens(device, workspaceId)) &&
              !staying.any((Device device) => _opens(device, workspaceId)),
        );
      }
    }
  });
}
