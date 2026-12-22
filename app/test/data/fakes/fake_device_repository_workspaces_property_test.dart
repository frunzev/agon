import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/app_server_refusal.dart';

import '../../support/random_inputs.dart';
import 'support/device_inputs.dart';
import 'support/picked_device_repositories.dart';

final class _JoinWatcher {
  _JoinWatcher({required this.repository, required this.workspaceId});

  final FakeDeviceRepository repository;
  final WorkspaceId workspaceId;
  final List<bool> seenJoined = <bool>[];

  void record() {
    final Device current = repository.currentDevice();
    seenJoined.add(current.workspaces.contains(workspaceId));
  }
}

void main() {
  test('test_add_device_to_workspace_property_joins_once_and_keeps_other_'
      'workspaces', () async {
    final Random random = seededRandom(64307);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PickedDevice? picked = buildRepositoryWithActiveOtherDevice(
        random,
      );
      if (picked == null) {
        continue;
      }
      final Device device = picked.device;
      final List<WorkspaceId> outside = <WorkspaceId>[
        for (final WorkspaceId workspaceId in sampleDeviceWorkspaceIds)
          if (!device.workspaces.contains(workspaceId)) workspaceId,
      ];
      if (outside.isEmpty) {
        continue;
      }
      final WorkspaceId joined = pickOne(random, outside);
      picked.repository.grantWorkspaceToCurrentDevice(joined);
      final List<Device> before = picked.repository.listDevices();
      final int notificationsBefore = picked.notifications.count;

      final Device after = await picked.repository.addDeviceToWorkspace(
        device.id,
        joined,
      );

      expect(after.workspaces, <WorkspaceId>[...device.workspaces, joined]);
      expectOtherDevicesUnchanged(
        before,
        picked.repository.listDevices(),
        changedId: device.id,
      );
      expect(picked.notifications.count, notificationsBefore + 1);
    }
  });

  test('test_add_device_to_workspace_property_a_member_is_refused_like_the_'
      'server', () async {
    final Random random = seededRandom(64308);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PickedDevice? picked = buildRepositoryWithWorkspaceMember(random);
      if (picked == null) {
        continue;
      }

      await expectLater(
        picked.repository.addDeviceToWorkspace(
          picked.device.id,
          pickOne(random, picked.device.workspaces),
        ),
        throwsStateError,
      );
      expectPickedDeviceUntouched(picked);
    }
  });

  test('test_add_device_to_workspace_property_a_revoked_device_is_refused_'
      'like_the_server', () async {
    final Random random = seededRandom(64309);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedDevices counted = buildCountedDeviceRepository(random);
      final Device? revoked = pickRevokedOtherDevice(random, counted.seeds);
      if (revoked == null) {
        continue;
      }
      final WorkspaceId workspaceId = pickOne(
        random,
        sampleDeviceWorkspaceIds,
      );

      await expectLater(
        counted.repository.addDeviceToWorkspace(revoked.id, workspaceId),
        throwsStateError,
      );
      expect(counted.repository.findDevice(revoked.id), same(revoked));
      expect(counted.notifications.count, 0);
    }
  });

  test('test_remove_device_from_workspace_property_leaves_and_keeps_other_'
      'workspaces', () async {
    final Random random = seededRandom(64310);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PickedDevice? picked = buildRepositoryWithWorkspaceMember(random);
      if (picked == null) {
        continue;
      }
      final Device device = picked.device;
      final WorkspaceId left = pickOne(random, device.workspaces);

      final Device after = await picked.repository.removeDeviceFromWorkspace(
        device.id,
        left,
      );

      expect(after.workspaces, <WorkspaceId>[
        for (final WorkspaceId workspaceId in device.workspaces)
          if (workspaceId != left) workspaceId,
      ]);
      expect(after.revoked, device.revoked);
      expect(picked.notifications.count, 1);
    }
  });

  test('test_remove_device_from_workspace_property_a_non_member_is_refused_'
      'like_the_server', () async {
    final Random random = seededRandom(64311);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedDevices counted = buildCountedDeviceRepository(random);
      final Device device = pickOne(random, counted.seeds);
      final WorkspaceId outsider = WorkspaceId(
        'outside-${randomText(random)}',
      );

      await expectLater(
        counted.repository.removeDeviceFromWorkspace(device.id, outsider),
        throwsA(
          isA<AppServerRefusal>().having(
            (AppServerRefusal refusal) => refusal.status,
            'status',
            404,
          ),
        ),
      );
      expect(counted.repository.findDevice(device.id), same(device));
      expect(counted.notifications.count, 0);
    }
  });

  test('test_remove_device_from_workspace_property_undoes_adding', () async {
    final Random random = seededRandom(64312);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PickedDevice? picked = buildRepositoryWithActiveOtherDevice(
        random,
      );
      if (picked == null) {
        continue;
      }
      final DeviceId deviceId = picked.device.id;
      final WorkspaceId fresh = WorkspaceId('fresh-${randomText(random)}');
      picked.repository.grantWorkspaceToCurrentDevice(fresh);

      await picked.repository.addDeviceToWorkspace(deviceId, fresh);
      final Device after = await picked.repository.removeDeviceFromWorkspace(
        deviceId,
        fresh,
      );

      expect(after.workspaces, picked.device.workspaces);
      expect(picked.notifications.count, 3);
    }
  });

  test('test_store_device_property_keeps_the_device_order', () async {
    final Random random = seededRandom(64313);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PickedDevice? picked = buildRepositoryWithActiveOtherDevice(
        random,
      );
      if (picked == null) {
        continue;
      }

      await picked.repository.revokeDevice(picked.device.id);

      expect(
        describeDeviceIds(picked.repository.listDevices()),
        describeDeviceIds(picked.seeds),
      );
    }
  });

  test('test_store_device_property_listeners_see_the_stored_device', () async {
    final Random random = seededRandom(64314);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedDevices counted = buildCountedDeviceRepository(random);
      final WorkspaceId fresh = WorkspaceId('fresh-${randomText(random)}');
      final _JoinWatcher watcher = _JoinWatcher(
        repository: counted.repository,
        workspaceId: fresh,
      );
      counted.repository.addListener(watcher.record);

      counted.repository.grantWorkspaceToCurrentDevice(fresh);

      expect(watcher.seenJoined, <bool>[true]);
    }
  });

  test('test_store_device_property_returns_the_stored_device', () async {
    final Random random = seededRandom(64315);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PickedDevice? picked = buildRepositoryWithActiveOtherDevice(
        random,
      );
      if (picked == null) {
        continue;
      }
      final DeviceId targetId = picked.device.id;
      final WorkspaceId fresh = WorkspaceId('fresh-${randomText(random)}');
      picked.repository.grantWorkspaceToCurrentDevice(fresh);

      final Device joined = await picked.repository.addDeviceToWorkspace(
        targetId,
        fresh,
      );

      expect(picked.repository.findDevice(targetId), same(joined));
    }
  });
}
