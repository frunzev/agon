import 'dart:math';

import 'package:agent_orchestration/features/devices/keep_backup/app_server_section.dart';
import 'package:agent_orchestration/features/devices/keep_backup/machine_backup_switch.dart';
import 'package:agent_orchestration/features/devices/keep_backup/server_group_text.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/runner_pages.dart';
import '../../../support/screens/app_server_section_harness.dart';

const String _sectionTitle = 'App server';
const String _hiddenPassword = 'hunter2';

final List<Device> _devices = buildRunnerDevices(peerAddressProblem: null)
    .listDevices();
final DeviceNames _deviceNames = DeviceNames(_devices);

List<String> _readRowTitles(WidgetTester tester) {
  return <String>[
    for (final ListRowMain row in tester.widgetList<ListRowMain>(
      find.byType(ListRowMain),
    ))
      row.title,
  ];
}

Set<DeviceId> _listMemberIds(AppServerGroup group) {
  return <DeviceId>{
    for (final AppServerMember member in group.members) member.deviceId,
  };
}

Set<String> _describeListedMachines(AppServerGroup group) {
  final Set<DeviceId> listedIds = _listMemberIds(group);
  for (final Device device in _devices) {
    final bool isAble = device.id == thisServerDeviceId
        ? group.canKeepBackup
        : canDeviceKeepServerBackup(device);
    if (isAble) {
      listedIds.add(device.id);
    }
  }
  return <String>{
    for (final DeviceId deviceId in listedIds)
      _deviceNames.describeDevice(deviceId),
  };
}

Future<FakeWorkspaceRepository> _pumpGroupWithMembers(
  WidgetTester tester,
  Random random,
) async {
  while (true) {
    final FakeWorkspaceRepository workspaces =
        await pumpRandomAppServerSection(tester, random);
    if (workspaces.findAppServerGroup().members.isNotEmpty) {
      return workspaces;
    }
  }
}

void main() {
  test('test_build_app_server_status_label_property_total_and_distinct', () {
    final Set<String> texts = <String>{};

    for (final AppServerState state in AppServerState.values) {
      final StatusLabel label = buildAppServerStatusLabel(state);
      expect(label.text.trim(), isNotEmpty);
      expect(label.icon, isNotNull);
      texts.add(label.text);
    }

    expect(texts, <String>{'Online', 'Unreachable'});
  });

  test('test_build_app_server_status_label_property_only_online_is_calm', () {
    for (final AppServerState state in AppServerState.values) {
      final StatusLabel label = buildAppServerStatusLabel(state);
      final bool isOnline = state == AppServerState.online;

      expect(label.tone == StatusTone.normal, isOnline);
      expect(label.icon == AppIconKind.online, isOnline);
      expect(label.tone == StatusTone.attention, !isOnline);
    }
  });

  testWidgets('test_app_server_section_build_property_each_machine_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(109101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeWorkspaceRepository workspaces = await _pumpGroupWithMembers(
        tester,
        random,
      );
      final AppServerGroup group = workspaces.findAppServerGroup();

      final List<String> titles = _readRowTitles(tester);
      expect(readAppServerTexts(tester).first, _sectionTitle);
      expect(titles.toSet(), hasLength(titles.length));
      expect(titles.toSet(), _describeListedMachines(group));
      expect(titles.take(group.members.length), <String>[
        for (final AppServerMember member in orderAppServerMembers(
          group.members,
        ))
          _deviceNames.describeDevice(member.deviceId),
      ]);
    }
  });

  testWidgets('test_app_server_section_build_property_active_has_no_switch', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(109102);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeWorkspaceRepository workspaces = await _pumpGroupWithMembers(
        tester,
        random,
      );
      final AppServerGroup group = workspaces.findAppServerGroup();

      int activeCount = 0;
      for (final AppServerMember member in group.members) {
        final String name = _deviceNames.describeDevice(member.deviceId);
        final bool isActive = member.standing == ServerStanding.active;
        activeCount += isActive ? 1 : 0;
        expect(
          findBackupSwitchOf(name),
          isActive ? findsNothing : findsOneWidget,
        );
      }
      expect(find.byType(StatusLabel), findsNWidgets(activeCount));
    }
  });

  testWidgets('test_app_server_section_build_property_switch_shows_choice', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(109103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeWorkspaceRepository workspaces = await _pumpGroupWithMembers(
        tester,
        random,
      );
      final AppServerGroup group = workspaces.findAppServerGroup();
      final Set<String> chosenNames = <String>{
        for (final AppServerMember member in group.members)
          _deviceNames.describeDevice(member.deviceId),
        for (final DeviceId deviceId in group.requestedBackups)
          _deviceNames.describeDevice(deviceId),
      };

      for (final MachineBackupSwitch machine
          in tester.widgetList<MachineBackupSwitch>(
            find.byType(MachineBackupSwitch),
          )) {
        expect(machine.isOn, chosenNames.contains(machine.deviceName));
      }
    }
  });

  testWidgets('test_app_server_section_build_property_this_device_marked', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(109104);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeWorkspaceRepository workspaces = await _pumpGroupWithMembers(
        tester,
        random,
      );
      final AppServerGroup group = workspaces.findAppServerGroup();

      final int markedCount = readAppServerTexts(tester)
          .where((String text) => text.startsWith(thisDevicePrefix))
          .length;
      final bool isListed =
          group.canKeepBackup ||
          _listMemberIds(group).contains(thisServerDeviceId);
      expect(markedCount, isListed ? 1 : 0);
    }
  });

  testWidgets('test_app_server_section_build_property_switch_flips_one', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(109105);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppServerGroup group = AppServerGroup(
        members: const <AppServerMember>[
          AppServerMember(
            deviceId: DeviceId('some-server'),
            standing: ServerStanding.active,
            copy: null,
          ),
        ],
        canKeepBackup: true,
      );
      final FakeWorkspaceRepository workspaces = buildServerWorkspaces(
        group: group,
        status: randomAppServerStatus(random),
      );
      await pumpAppServerSection(tester, random, workspaces);
      final Device device = pickOne(random, <Device>[
        for (final Device candidate in _devices)
          if (canDeviceKeepServerBackup(candidate)) candidate,
      ]);
      final Finder machineSwitch = findBackupSwitchOf(device.name);

      await tester.ensureVisible(machineSwitch);
      await tester.tap(machineSwitch);
      await tester.pumpAndSettle();
      final AppServerGroup turnedOn = workspaces.findAppServerGroup();
      await tester.ensureVisible(machineSwitch);
      await tester.tap(machineSwitch);
      await tester.pumpAndSettle();

      expect(_listMemberIds(turnedOn), <DeviceId>{
        ..._listMemberIds(group),
        device.id,
      });
      expect(
        _listMemberIds(workspaces.findAppServerGroup()),
        _listMemberIds(group),
      );
    }
  });

  testWidgets('test_app_server_section_build_property_standalone_is_one_row', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(109106);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppServerStatus status = randomAppServerStatus(random);
      final FakeWorkspaceRepository workspaces = buildServerWorkspaces(
        group: AppServerGroup(
          members: const <AppServerMember>[],
          canKeepBackup: random.nextBool(),
        ),
        status: status,
      );
      await pumpAppServerSection(tester, random, workspaces);

      expect(_readRowTitles(tester), <String>[
        describeServerHost(status.address),
      ]);
      expect(find.byType(MachineBackupSwitch), findsNothing);
      final StatusLabel label = tester.widget(find.byType(StatusLabel));
      expect(label.text, buildAppServerStatusLabel(status.state).text);
      for (final String text in readAppServerTexts(tester)) {
        expect(text, isNot(contains(_hiddenPassword)));
      }

      await workspaces.retryAppServer();
      await tester.pump();
      expect(find.text('Online'), findsOneWidget);
    }
  });
}
