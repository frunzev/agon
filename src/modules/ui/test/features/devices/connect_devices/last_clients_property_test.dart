import 'dart:math';

import 'package:agent_orchestration/features/devices/connect_devices/last_clients.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_device_records.dart';
import '../../../support/random_inputs.dart';
import '../../../support/sample_scopes.dart';

bool _isOnlyOpener(
  Device device,
  WorkspaceId workspaceId,
  List<Device> devices,
) {
  final Iterable<Device> openers = devices.where(
    (Device candidate) =>
        !candidate.revoked &&
        candidate.role != DeviceRole.runner &&
        candidate.workspacesNamedByServer.contains(workspaceId),
  );
  return openers.length == 1 && identical(openers.single, device);
}

void main() {
  test('test_list_workspaces_only_opened_by_property_no_other_opens_them', () {
    final Random random = seededRandom(181401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Device device = randomDeviceRecord(random, approvedBy: null);
      final List<Device> devices = <Device>[
        ...randomDeviceRecords(random),
        device,
      ]..shuffle(random);

      final List<WorkspaceId> lost = listWorkspacesOnlyOpenedBy(
        device: device,
        devices: devices,
      );

      for (final WorkspaceId workspaceId in sampleWorkspaceIds) {
        expect(
          lost.contains(workspaceId),
          _isOnlyOpener(device, workspaceId, devices),
        );
      }
    }
  });
}
