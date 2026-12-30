import 'dart:math';

import 'package:agent_orchestration/features/devices/change_role/change_device_role_dialog.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:agent_orchestration/shared/presentation/device_data_text.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/random_inputs.dart';
import 'support/other_live_devices.dart';
import 'support/random_devices_checks.dart';
import 'support/random_devices_page.dart';

const String _revokeLabel = 'Revoke';
const String _pairLabel = 'Pair a device';

final class _DeviceRow {
  const _DeviceRow({
    required this.device,
    required this.row,
    required this.dependencies,
  });

  final Device device;
  final Finder row;
  final AppDependencies dependencies;

  DeviceId get thisDeviceId {
    return dependencies.deviceRepository.currentDevice().id;
  }

  AppServerMember? get serverMember {
    return findAppServerMember(
      group: dependencies.workspaceRepository.findAppServerGroup(),
      deviceId: device.id,
    );
  }

  RunnerReach? get runnerReach {
    for (final Runner runner in dependencies.runnerRepository.listRunners()) {
      if (runner.deviceId == device.id) {
        return findRunnerReach(
          runner: runner,
          server: dependencies.workspaceRepository.findAppServerStatus(),
        );
      }
    }
    return null;
  }

  String describePresenceByModel() {
    final DateTime now = dependencies.clock.now();
    switch (runnerReach) {
      case RunnerReach.reachable:
        return onlineDeviceText;
      case RunnerReach.unreachable:
        return describeUnreachableDevice(device, now);
      case RunnerReach.offline || null:
        return describeDevicePresence(
          device: device,
          thisDeviceId: thisDeviceId,
          server: dependencies.workspaceRepository.findAppServerStatus(),
          now: now,
        );
    }
  }

  void expectShows(String text) {
    expect(findTextInRow(row, text), findsWidgets, reason: text);
  }
}

String _describeWorkspacesByModel(Device device) {
  return <String>[
    for (final Workspace workspace in galleryWorkspaces)
      if (device.workspaces.contains(workspace.id)) workspace.name,
  ].join(', ');
}

_DeviceRow _buildDeviceRow(AppDependencies dependencies, Device device) {
  return _DeviceRow(
    device: device,
    row: findSectionRow(allDevicesSectionTitle, device.id),
    dependencies: dependencies,
  );
}

Future<void> _checkEveryDeviceRow(
  WidgetTester tester, {
  required int seed,
  required ShownRowCheck<_DeviceRow> check,
}) async {
  await checkEveryShownRow<_DeviceRow>(
    tester,
    seed: seed,
    listShown: listLiveDevices,
    buildRow: _buildDeviceRow,
    check: check,
  );
}

void main() {
  testWidgets('test_all_devices_section_build_property_rows_skip_revoked', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildRandomDevicesDependencies(
        random,
      );
      await pumpCompactDevicesPage(
        tester,
        random: random,
        dependencies: dependencies,
      );

      for (final Device device
          in dependencies.deviceRepository.listDevices()) {
        final Finder row = findSectionRow(allDevicesSectionTitle, device.id);
        expect(row, device.revoked ? findsNothing : findsOneWidget);
      }
    }
  });

  testWidgets('test_all_devices_section_build_property_revoke_all_but_self', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73302);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildRandomDevicesDependencies(
        random,
      );
      await pumpDevicesPage(
        tester,
        random: random,
        dependencies: dependencies,
      );

      final Finder revokeButtons = findTextInRow(
        findDevicesSection(allDevicesSectionTitle),
        _revokeLabel,
      );
      final int liveCount = listLiveDevices(dependencies).length;
      expect(tester.takeException(), isNull);
      expect(revokeButtons, findsNWidgets(liveCount - 1));
    }
  });

  testWidgets('test_all_devices_section_build_property_heading_and_pairing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73303);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpDevicesPage(
        tester,
        random: random,
        dependencies: buildRandomDevicesDependencies(random),
      );

      final Finder section = findDevicesSection(allDevicesSectionTitle);
      expect(tester.takeException(), isNull);
      expect(section, findsOneWidget);
      expect(findTextInRow(section, _pairLabel), findsOneWidget);
    }
  });

  testWidgets('test_build_row_property_role_follows_server_standing', (
    WidgetTester tester,
  ) async {
    await _checkEveryDeviceRow(
      tester,
      seed: 73304,
      check: (_DeviceRow deviceRow) {
        deviceRow.expectShows(
          describeDeviceRole(
            role: deviceRow.device.role,
            serverMember: deviceRow.serverMember,
          ),
        );
      },
    );
  });

  testWidgets('test_build_row_property_presence_and_revoke_button', (
    WidgetTester tester,
  ) async {
    await _checkEveryDeviceRow(
      tester,
      seed: 73306,
      check: (_DeviceRow deviceRow) {
        final bool isThisDevice =
            deviceRow.device.id == deviceRow.thisDeviceId;
        deviceRow.expectShows(deviceRow.describePresenceByModel());
        expect(
          findTextInRow(deviceRow.row, _revokeLabel),
          isThisDevice ? findsNothing : findsOneWidget,
        );
      },
    );
  });

  testWidgets('test_build_row_property_names_the_workspaces_it_is_used_in', (
    WidgetTester tester,
  ) async {
    await _checkEveryDeviceRow(
      tester,
      seed: 73307,
      check: (_DeviceRow deviceRow) {
        deviceRow.expectShows(_describeWorkspacesByModel(deviceRow.device));
      },
    );
  });

  testWidgets('test_build_row_property_only_this_device_says_so', (
    WidgetTester tester,
  ) async {
    await _checkEveryDeviceRow(
      tester,
      seed: 73308,
      check: (_DeviceRow deviceRow) {
        final bool isThisDevice =
            deviceRow.device.id == deviceRow.thisDeviceId;
        expect(
          findTextInRow(deviceRow.row, thisDeviceLabel),
          isThisDevice ? findsOneWidget : findsNothing,
        );
      },
    );
  });

  testWidgets('test_build_row_property_only_computers_change_their_role', (
    WidgetTester tester,
  ) async {
    await _checkEveryDeviceRow(
      tester,
      seed: 73309,
      check: (_DeviceRow deviceRow) {
        final bool isComputer = deviceRow.device.kind == DeviceKind.computer;
        expect(
          find.descendant(
            of: deviceRow.row,
            matching: find.byTooltip(changeDeviceRoleLabel),
          ),
          isComputer ? findsOneWidget : findsNothing,
        );
      },
    );
  });
}
