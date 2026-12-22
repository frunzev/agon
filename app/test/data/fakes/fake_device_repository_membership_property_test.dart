import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

import '../../support/random_inputs.dart';
import 'support/device_inputs.dart';
import 'support/picked_device_repositories.dart';

const int _notFoundStatus = 404;
const String _missingMemberReason = 'the workspace member was not found';

WorkspaceId _randomFreshWorkspace(Random random) {
  return WorkspaceId('fresh-${randomText(random)}');
}

DeviceId _randomUnknownDevice(Random random) {
  return DeviceId('unknown-${randomText(random)}');
}

Matcher _isMissingMember() {
  return isA<AppServerRefusal>()
      .having(
        (AppServerRefusal refusal) => refusal.status,
        'status',
        _notFoundStatus,
      )
      .having(
        (AppServerRefusal refusal) => refusal.message,
        'reason',
        _missingMemberReason,
      );
}

void main() {
  test('test_revoke_device_property_revoking_twice_is_refused_as_a_'
      'conflict', () async {
    final Random random = seededRandom(71301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RevokedPick? revoking = await revokeRandomActiveOtherDevice(
        random,
      );
      if (revoking == null) {
        continue;
      }
      final PickedDevice picked = revoking.picked;

      await expectLater(
        picked.repository.revokeDevice(picked.device.id),
        throwsStateError,
      );

      expect(
        picked.repository.findDevice(picked.device.id),
        same(revoking.revoked),
      );
      expect(picked.notifications.count, 1);
    }
  });

  test('test_revoke_device_property_keeps_the_workspace_'
      'memberships', () async {
    final Random random = seededRandom(71302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RevokedPick? revoking = await revokeRandomActiveOtherDevice(
        random,
      );
      if (revoking == null) {
        continue;
      }

      expectRevokedKeepingWorkspaces(revoking);
    }
  });

  test('test_revoke_device_property_a_refused_revoke_changes_'
      'nothing', () async {
    final Random random = seededRandom(71303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedDevices counted = buildCountedDeviceRepository(random);
      final Device? revokedOther = pickRevokedOtherDevice(
        random,
        counted.seeds,
      );

      await expectLater(
        counted.repository.revokeDevice(deviceTestThisDevice),
        throwsStateError,
      );
      await expectLater(
        counted.repository.revokeDevice(_randomUnknownDevice(random)),
        throwsA(isA<RecordNotFound>()),
      );
      if (revokedOther != null) {
        await expectLater(
          counted.repository.revokeDevice(revokedOther.id),
          throwsStateError,
        );
      }

      expect(counted.repository.listDevices(), orderedEquals(counted.seeds));
      expect(counted.notifications.count, 0);
    }
  });

  test('test_add_device_to_workspace_property_adding_twice_is_refused_as_a_'
      'conflict', () async {
    final Random random = seededRandom(71304);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PickedDevice? picked = buildRepositoryWithActiveOtherDevice(
        random,
      );
      if (picked == null) {
        continue;
      }
      final Device target = picked.device;
      final WorkspaceId fresh = _randomFreshWorkspace(random);
      picked.repository.grantWorkspaceToCurrentDevice(fresh);

      await picked.repository.addDeviceToWorkspace(target.id, fresh);
      await expectLater(
        picked.repository.addDeviceToWorkspace(target.id, fresh),
        throwsStateError,
      );

      final List<WorkspaceId> joined = picked.repository
          .findDevice(target.id)
          .workspaces;
      final Iterable<WorkspaceId> freshEntries = joined.where(
        (WorkspaceId joinedId) => joinedId == fresh,
      );
      expect(freshEntries, hasLength(1));
      expect(picked.notifications.count, 2);
    }
  });

  test('test_add_device_to_workspace_property_an_unknown_device_is_not_'
      'found', () async {
    final Random random = seededRandom(71305);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedDevices counted = buildCountedDeviceRepository(random);
      final DeviceId unknown = _randomUnknownDevice(random);

      await expectLater(
        counted.repository.addDeviceToWorkspace(
          unknown,
          pickOne(random, sampleDeviceWorkspaceIds),
        ),
        throwsA(
          isA<RecordNotFound>().having(
            (RecordNotFound refusal) => refusal.identifier,
            'identifier',
            unknown.value,
          ),
        ),
      );
      expect(counted.repository.listDevices(), orderedEquals(counted.seeds));
      expect(counted.notifications.count, 0);
    }
  });

  test('test_add_device_to_workspace_property_a_device_revoked_after_joining_'
      'cannot_join_again', () async {
    final Random random = seededRandom(71306);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PickedDevice? picked = buildRepositoryWithActiveOtherDevice(
        random,
      );
      if (picked == null) {
        continue;
      }
      final Device target = picked.device;
      final WorkspaceId first = _randomFreshWorkspace(random);
      final WorkspaceId second = WorkspaceId('${first.value}-second');
      picked.repository.grantWorkspaceToCurrentDevice(first);
      picked.repository.grantWorkspaceToCurrentDevice(second);

      await picked.repository.addDeviceToWorkspace(target.id, first);
      final Device revoked = await picked.repository.revokeDevice(target.id);
      await expectLater(
        picked.repository.addDeviceToWorkspace(target.id, second),
        throwsStateError,
      );
      await expectLater(
        picked.repository.addDeviceToWorkspace(target.id, first),
        throwsStateError,
      );

      expect(picked.repository.findDevice(target.id), same(revoked));
      expect(revoked.workspaces, contains(first));
    }
  });

  test('test_remove_device_from_workspace_property_a_non_member_is_a_missing_'
      'workspace_member', () async {
    final Random random = seededRandom(71307);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedDevices counted = buildCountedDeviceRepository(random);
      final Device device = pickOne(random, counted.seeds);

      await expectLater(
        counted.repository.removeDeviceFromWorkspace(
          device.id,
          _randomFreshWorkspace(random),
        ),
        throwsA(_isMissingMember()),
      );
      expect(counted.repository.listDevices(), orderedEquals(counted.seeds));
      expect(counted.notifications.count, 0);
    }
  });

  test('test_remove_device_from_workspace_property_removing_twice_is_not_'
      'found_the_second_time', () async {
    final Random random = seededRandom(71308);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PickedDevice? picked = buildRepositoryWithWorkspaceMember(random);
      if (picked == null) {
        continue;
      }
      final DeviceId deviceId = picked.device.id;
      final WorkspaceId left = pickOne(random, picked.device.workspaces);

      final Device after = await picked.repository.removeDeviceFromWorkspace(
        deviceId,
        left,
      );
      await expectLater(
        picked.repository.removeDeviceFromWorkspace(deviceId, left),
        throwsA(_isMissingMember()),
      );

      expect(picked.repository.findDevice(deviceId), same(after));
      expect(picked.notifications.count, 1);
    }
  });

  test('test_remove_device_from_workspace_property_an_unknown_device_is_not_'
      'found', () async {
    final Random random = seededRandom(71309);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedDevices counted = buildCountedDeviceRepository(random);

      await expectLater(
        counted.repository.removeDeviceFromWorkspace(
          _randomUnknownDevice(random),
          pickOne(random, sampleDeviceWorkspaceIds),
        ),
        throwsA(isA<RecordNotFound>()),
      );
      expect(counted.repository.listDevices(), orderedEquals(counted.seeds));
      expect(counted.notifications.count, 0);
    }
  });

  test('test_remove_device_from_workspace_property_a_revoked_member_can_'
      'still_leave', () async {
    final Random random = seededRandom(71310);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedDevices counted = buildCountedDeviceRepository(random);
      final Device? revoked = pickRevokedOtherDevice(random, counted.seeds);
      if (revoked == null || revoked.workspaces.isEmpty) {
        continue;
      }
      final WorkspaceId left = pickOne(random, revoked.workspaces);

      final Device after = await counted.repository.removeDeviceFromWorkspace(
        revoked.id,
        left,
      );

      expect(after.workspaces, isNot(contains(left)));
      expect(after.revoked, isTrue);
      expect(counted.notifications.count, 1);
    }
  });
}
