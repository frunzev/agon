import 'dart:math';

import 'package:agent_orchestration/features/devices/keep_backup/server_group_text.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/node_json_primitives.dart';
import '../../../support/random_inputs.dart';

const int _mostMembers = 7;

AppServerMember _randomMember(Random random, ServerStanding standing) {
  return AppServerMember(
    deviceId: DeviceId(randomDeviceIdText(random)),
    standing: standing,
    copy: random.nextBool()
        ? null
        : BackupCopy(
            changesBehind: random.nextInt(1000),
            verifiedAt: randomUtcMoment(random),
          ),
  );
}

List<AppServerMember> _randomMembers(Random random) {
  final int memberCount = random.nextInt(_mostMembers + 1);
  return <AppServerMember>[
    for (int i = 0; i < memberCount; i += 1)
      _randomMember(random, pickOne(random, ServerStanding.values)),
  ];
}

void main() {
  test('test_order_app_server_members_property_actives_first_stable', () {
    final Random random = seededRandom(94600);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<AppServerMember> members = _randomMembers(random);

      final List<AppServerMember> ordered = orderAppServerMembers(members);

      expect(ordered, <AppServerMember>[
        for (final AppServerMember member in members)
          if (member.standing == ServerStanding.active) member,
        for (final AppServerMember member in members)
          if (member.standing == ServerStanding.backup) member,
      ]);
    }
  });

  test('test_order_app_server_members_property_ordering_is_idempotent', () {
    final Random random = seededRandom(94601);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<AppServerMember> ordered = orderAppServerMembers(
        _randomMembers(random),
      );

      expect(orderAppServerMembers(ordered), orderedEquals(ordered));
    }
  });

  test('test_order_app_server_members_property_input_kept_result_fixed', () {
    final Random random = seededRandom(94602);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<AppServerMember> members = _randomMembers(random);
      final List<AppServerMember> membersCopy = List<AppServerMember>.of(
        members,
      );

      final List<AppServerMember> ordered = orderAppServerMembers(members);

      expect(members, orderedEquals(membersCopy));
      final AppServerMember extra = _randomMember(
        random,
        ServerStanding.backup,
      );
      expect(() => ordered.add(extra), throwsUnsupportedError);
    }
  });

  test('test_order_app_server_members_property_new_member_lands_at_edge', () {
    final Random random = seededRandom(94603);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<AppServerMember> members = _randomMembers(random);
      final AppServerMember newActive = _randomMember(
        random,
        ServerStanding.active,
      );
      final AppServerMember newBackup = _randomMember(
        random,
        ServerStanding.backup,
      );

      final List<AppServerMember> ordered = orderAppServerMembers(
        <AppServerMember>[newActive, ...members, newBackup],
      );

      expect(ordered.first, same(newActive));
      expect(ordered.last, same(newBackup));
    }
  });

  test('test_describe_server_backup_property_ends_with_the_copy_state', () {
    final Random random = seededRandom(94604);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String copyState = randomText(random);

      final String text = describeServerBackup(copyState);

      expect(text, 'Backup · $copyState');
    }
  });

  test('test_describe_machine_without_backup_property_shows_a_request', () {
    final String requested = describeMachineWithoutBackup(
      isBackupRequested: true,
    );
    final String unrequested = describeMachineWithoutBackup(
      isBackupRequested: false,
    );

    expect(requested, startsWith('Backup · '));
    expect(unrequested, 'No backup');
  });
}
