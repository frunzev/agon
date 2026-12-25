import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/screens/devices/change_device_role_dialog.dart';
import 'package:agent_orchestration/screens/devices/revoke_device_dialog.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/terminals/terminal_offer.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/item_menus.dart';
import '../../support/random_inputs.dart';
import '../shared/support/deletion_review_harness.dart';
import '../support/row_menu_checks.dart';
import 'support/random_devices_page.dart';

const String _openLabel = 'Open';
const String _removeLabel = 'Remove';
const String _revokeLabel = 'Revoke';
const String _confirmRevokeLabel = 'Revoke device';

typedef _DevicesPage = ({
  AppDependencies dependencies,
  AppNavigation navigation,
});

Future<_DevicesPage> _openDevices(WidgetTester tester, Random random) async {
  final AppDependencies dependencies = buildRandomDevicesDependencies(random);
  final AppNavigation navigation = await pumpDevicesPage(
    tester,
    random: random,
    dependencies: dependencies,
  );
  return (dependencies: dependencies, navigation: navigation);
}

bool _hasRunner(AppDependencies dependencies, DeviceId deviceId) {
  for (final Runner runner in dependencies.runnerRepository.listRunners()) {
    if (runner.deviceId == deviceId) {
      return true;
    }
  }
  return false;
}

bool _hasTerminal(AppDependencies dependencies, DeviceId deviceId) {
  return dependencies.runnerRepository.listRunners().any(
    (Runner runner) =>
        runner.deviceId == deviceId &&
        offersTerminal(
          runner: runner,
          thisDevice: dependencies.deviceRepository.currentDevice(),
          serverState: dependencies.workspaceRepository
              .findAppServerStatus()
              .state,
        ),
  );
}

bool _isThisDevice(AppDependencies dependencies, DeviceId deviceId) {
  return dependencies.deviceRepository.currentDevice().id == deviceId;
}

List<String> _expectedMemberLabels(
  AppDependencies dependencies,
  DeviceId deviceId,
) {
  return <String>[
    if (_hasRunner(dependencies, deviceId)) _openLabel,
    if (_hasTerminal(dependencies, deviceId)) openTerminalLabel,
    if (!_isThisDevice(dependencies, deviceId)) _removeLabel,
  ];
}

List<String> _expectedAllDevicesLabels(
  AppDependencies dependencies,
  Device device,
) {
  return <String>[
    if (device.kind == DeviceKind.computer) changeDeviceRoleLabel,
    if (!_isThisDevice(dependencies, device.id)) _revokeLabel,
  ];
}

List<Device> _listLiveDevices(AppDependencies dependencies) {
  return <Device>[
    for (final Device device in dependencies.deviceRepository.listDevices())
      if (!device.revoked) device,
  ];
}

String _nameOf(Device device) => device.name;

Finder _findNameInSection(String sectionTitle, Device device) {
  return find.descendant(
    of: findDevicesSection(sectionTitle),
    matching: find.text(device.name),
  );
}

ListRowData _findSectionRowData(
  WidgetTester tester,
  String sectionTitle,
  DeviceId deviceId,
) {
  return findListedRow(
    tester,
    screen: findDevicesSection(sectionTitle),
    key: ValueKey<DeviceId>(deviceId),
  );
}

Set<DeviceId> _listMemberIds(AppDependencies dependencies) {
  return <DeviceId>{
    for (final Device device in listLiveMembers(dependencies)) device.id,
  };
}

Device _findDevice(AppDependencies dependencies, DeviceId deviceId) {
  return dependencies.deviceRepository.listDevices().firstWhere(
    (Device device) => device.id == deviceId,
  );
}

void main() {
  testWidgets('test_workspace_devices_section_list_member_actions_property_'
      'offers_open_for_runners_and_remove_for_others', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _DevicesPage page = await _openDevices(tester, random);

      for (final Device device in listLiveMembers(page.dependencies)) {
        final ListRowData row = _findSectionRowData(
          tester,
          workspaceSectionTitle,
          device.id,
        );
        expect(
          readActionLabels(row),
          _expectedMemberLabels(page.dependencies, device.id),
        );
      }
    }
  });

  testWidgets('test_workspace_devices_section_list_member_actions_property_'
      'acts_on_the_clicked_device_only', (WidgetTester tester) async {
    final Random random = seededRandom(97702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _DevicesPage page = await _openDevices(tester, random);
      final List<Device> clickable = <Device>[
        for (final Device device in listUniquelyTitled(
          listLiveMembers(page.dependencies),
          titleOf: _nameOf,
        ))
          if (_expectedMemberLabels(page.dependencies, device.id).isNotEmpty)
            device,
      ];
      if (clickable.isEmpty) {
        continue;
      }
      final Device device = pickOne(random, clickable);
      final List<String> labels = _expectedMemberLabels(
        page.dependencies,
        device.id,
      );
      final String label = pickOne(random, labels);
      final Set<DeviceId> membersBefore = _listMemberIds(page.dependencies);

      await rightClick(
        tester,
        _findNameInSection(workspaceSectionTitle, device),
      );
      expect(readMenuLabels(), labels);
      await chooseMenuEntry(tester, label);

      final Set<DeviceId> membersAfter = _listMemberIds(page.dependencies);
      if (label == _openLabel) {
        expect(page.navigation.currentRoute, RunnerDetailRoute(device.id));
        expect(membersAfter, membersBefore);
      } else if (label == openTerminalLabel) {
        expect(page.navigation.currentRoute, RunnerTerminalRoute(device.id));
        expect(membersAfter, membersBefore);
      } else if (find.byType(ActionRefusalDialog).evaluate().isEmpty) {
        expect(membersAfter, membersBefore.difference(<DeviceId>{device.id}));
      } else {
        expect(membersAfter, membersBefore);
      }
    }
  });

  testWidgets('test_all_devices_section_build_row_property_offers_revoke_for_'
      'every_other_device', (WidgetTester tester) async {
    final Random random = seededRandom(97703);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _DevicesPage page = await _openDevices(tester, random);

      for (final Device device in _listLiveDevices(page.dependencies)) {
        final ListRowData row = _findSectionRowData(
          tester,
          allDevicesSectionTitle,
          device.id,
        );
        expect(
          readActionLabels(row),
          _expectedAllDevicesLabels(page.dependencies, device),
        );
      }
    }
  });

  testWidgets('test_all_devices_section_build_row_property_revoke_asks_'
      'before_revoking_only_that_device', (WidgetTester tester) async {
    final Random random = seededRandom(97704);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _DevicesPage page = await _openDevices(tester, random);
      final List<Device> others = <Device>[
        for (final Device device in listUniquelyTitled(
          _listLiveDevices(page.dependencies),
          titleOf: _nameOf,
        ))
          if (!_isThisDevice(page.dependencies, device.id)) device,
      ];
      if (others.isEmpty) {
        continue;
      }
      final Device device = pickOne(random, others);
      final List<Device> liveBefore = _listLiveDevices(page.dependencies);

      await chooseOnRow(
        tester,
        rowTarget: _findNameInSection(allDevicesSectionTitle, device),
        label: _revokeLabel,
      );
      expect(find.byType(RevokeDeviceDialog), findsOneWidget);
      expect(find.text('Revoke ${device.name}?'), findsOneWidget);
      expect(_listLiveDevices(page.dependencies), liveBefore);

      await tapAppButton(tester, _confirmRevokeLabel);

      final bool isRefused = find
          .byType(ActionRefusalDialog)
          .evaluate()
          .isNotEmpty;
      expect(_findDevice(page.dependencies, device.id).revoked, !isRefused);
      for (final Device other in liveBefore) {
        if (other.id != device.id) {
          expect(_findDevice(page.dependencies, other.id).revoked, isFalse);
        }
      }
    }
  });
}
