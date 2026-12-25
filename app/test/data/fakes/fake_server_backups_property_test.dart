import 'dart:math';

import 'package:agent_orchestration/data/fakes/fake_server_backups.dart';
import 'package:agent_orchestration/data/models/app_server_group.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/workspace_inputs.dart';

DeviceId _randomOutsider(Random random) {
  return DeviceId('outsider ${randomText(random)}');
}

void _expectSameThisDevice(AppServerGroup after, AppServerGroup before) {
  expect(after.thisDeviceStanding, before.thisDeviceStanding);
  expect(after.canKeepBackup, before.canKeepBackup);
}

void main() {
  test('test_start_backup_on_machine_property_adds_one_backup_or_refuses', () {
    final Random random = seededRandom(88201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppServerGroup group = randomAppServerGroup(random);
      final DeviceId deviceId = _randomOutsider(random);

      if (!hasActiveServer(group)) {
        expect(
          () => startBackupOnMachine(group: group, deviceId: deviceId),
          throwsRefusalWith(noActiveServerProblem),
        );
        continue;
      }
      final AppServerGroup started = startBackupOnMachine(
        group: group,
        deviceId: deviceId,
      );

      expect(describeServerMembers(started), <String>[
        ...describeServerMembers(group),
        '${deviceId.value} ${ServerStanding.backup.name}',
      ]);
      _expectSameThisDevice(started, group);
    }
  });

  test('test_start_backup_on_machine_property_a_member_changes_nothing', () {
    final Random random = seededRandom(88202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppServerGroup group = randomAppServerGroup(random);

      for (final AppServerMember member in group.members) {
        expect(
          startBackupOnMachine(group: group, deviceId: member.deviceId),
          same(group),
        );
      }
    }
  });

  test('test_stop_backup_on_machine_property_removes_only_a_backup', () {
    final Random random = seededRandom(88203);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppServerGroup group = randomAppServerGroup(random);
      expect(
        () => stopBackupOnMachine(
          group: group,
          deviceId: _randomOutsider(random),
        ),
        throwsRefusalWith(notKeepingServerProblem),
      );

      for (final AppServerMember member in group.members) {
        if (member.standing == ServerStanding.active) {
          expect(
            () => stopBackupOnMachine(group: group, deviceId: member.deviceId),
            throwsRefusalWith(notKeepingServerProblem),
          );
          continue;
        }
        final AppServerGroup stopped = stopBackupOnMachine(
          group: group,
          deviceId: member.deviceId,
        );

        final List<String> otherMembers = describeServerMembers(group)
          ..remove('${member.deviceId.value} ${member.standing.name}');
        expect(describeServerMembers(stopped), otherMembers);
        _expectSameThisDevice(stopped, group);
      }
    }
  });
}
