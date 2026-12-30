import 'dart:math';

import 'package:agent_orchestration/features/agents/run_agent/runner_status_label.dart';
import 'package:agent_orchestration/features/workspaces/choose_devices/slots_indicator.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/device_data_text.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../devices/connect_devices/support/random_devices_checks.dart';
import '../../devices/connect_devices/support/random_devices_page.dart';

const String _noSlotsText = '—';
const String _noneFreeText = 'None free';
const String _unknownSlotsText = 'Unknown';

final class _MemberRow {
  const _MemberRow({
    required this.device,
    required this.runner,
    required this.row,
    required this.dependencies,
  });

  final Device device;
  final Runner? runner;
  final Finder row;
  final AppDependencies dependencies;

  bool get isThisDevice {
    return device.id == dependencies.deviceRepository.currentDevice().id;
  }

  RunnerReach findReach(Runner shownRunner) {
    return findRunnerReach(
      runner: shownRunner,
      server: dependencies.workspaceRepository.findAppServerStatus(),
    );
  }

  void expectShows(String text) {
    expect(findTextInRow(row, text), findsWidgets, reason: text);
  }
}

Runner? _findRunnerByModel(AppDependencies dependencies, DeviceId deviceId) {
  for (final Runner runner in dependencies.runnerRepository.listRunners()) {
    if (runner.deviceId == deviceId) {
      return runner;
    }
  }
  return null;
}

_MemberRow _buildMemberRow(AppDependencies dependencies, Device device) {
  return _MemberRow(
    device: device,
    runner: _findRunnerByModel(dependencies, device.id),
    row: findSectionRow(workspaceSectionTitle, device.id),
    dependencies: dependencies,
  );
}

Future<void> _checkEveryMemberRow(
  WidgetTester tester, {
  required int seed,
  required ShownRowCheck<_MemberRow> check,
}) async {
  await checkEveryShownRow<_MemberRow>(
    tester,
    seed: seed,
    listShown: listLiveMembers,
    buildRow: _buildMemberRow,
    check: check,
  );
}

void _expectDeviceLine(_MemberRow memberRow) {
  expect(
    findTextInRow(memberRow.row, thisDeviceLabel),
    memberRow.isThisDevice ? findsOneWidget : findsNothing,
  );
}

void _expectRole(_MemberRow memberRow) {
  final AppServerMember? serverMember = findAppServerMember(
    group: memberRow.dependencies.workspaceRepository.findAppServerGroup(),
    deviceId: memberRow.device.id,
  );
  memberRow.expectShows(
    describeDeviceRole(
      role: memberRow.device.role,
      serverMember: serverMember,
    ),
  );
}

void _expectRunnerMeta(_MemberRow memberRow) {
  final Runner? runner = memberRow.runner;
  if (runner == null) {
    memberRow.expectShows(_noSlotsText);
    memberRow.expectShows(
      describeDevicePresence(
        device: memberRow.device,
        thisDeviceId: memberRow.dependencies.deviceRepository
            .currentDevice()
            .id,
        server: memberRow.dependencies.workspaceRepository
            .findAppServerStatus(),
        now: memberRow.dependencies.clock.now(),
      ),
    );
    return;
  }
  final RunnerReach reach = memberRow.findReach(runner);
  memberRow.expectShows(
    buildRunnerStatusLabel(runner: runner, reach: reach).text,
  );
  expect(findTextInRow(memberRow.row, _noSlotsText), findsNothing);
}

void _expectSlots(_MemberRow memberRow) {
  final Runner? runner = memberRow.runner;
  if (runner == null) {
    return;
  }
  final Finder indicator = find.descendant(
    of: memberRow.row,
    matching: find.byType(SlotsIndicator),
  );
  if (memberRow.findReach(runner) != RunnerReach.reachable) {
    expect(indicator, findsNothing);
    return;
  }
  final Element shownElement = indicator.evaluate().single;
  final SlotsIndicator shown = shownElement.widget as SlotsIndicator;
  expect(shown.total, runner.slotsTotal);
  expect(shown.busy, runner.slotsBusy);
}

String _describeSlotsByModel(Runner runner, RunnerReach reach) {
  switch (reach) {
    case RunnerReach.reachable:
      return '${runner.slotsBusy} of ${runner.slotsTotal} busy';
    case RunnerReach.unreachable:
      return _unknownSlotsText;
    case RunnerReach.offline:
      return _noneFreeText;
  }
}

void main() {
  testWidgets('test_build_member_row_property_line_names_kind_and_offers', (
    WidgetTester tester,
  ) async {
    await _checkEveryMemberRow(tester, seed: 73201, check: _expectDeviceLine);
  });

  testWidgets('test_build_member_row_property_role_follows_server_standing', (
    WidgetTester tester,
  ) async {
    await _checkEveryMemberRow(tester, seed: 73202, check: _expectRole);
  });

  testWidgets('test_build_member_row_property_only_runner_rows_open_a_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73203);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildRandomDevicesDependencies(
        random,
      );
      final AppNavigation navigation = await pumpCompactDevicesPage(
        tester,
        random: random,
        dependencies: dependencies,
      );
      final Device device = pickOne(random, listLiveMembers(dependencies));
      final Runner? runner = _findRunnerByModel(dependencies, device.id);
      final Finder row = findSectionRow(workspaceSectionTitle, device.id);
      final AppRoute routeBefore = navigation.currentRoute;
      const Offset insideRowCorner = Offset(6, 14);

      await tester.ensureVisible(row);
      await pumpFrames(tester);
      await tester.tapAt(tester.getTopLeft(row) + insideRowCorner);
      await pumpFrames(tester);

      final AppRoute expected = runner == null
          ? routeBefore
          : RunnerDetailRoute(device.id);
      expect(navigation.currentRoute, expected);
    }
  });

  testWidgets('test_build_runner_meta_property_runner_or_presence_shown', (
    WidgetTester tester,
  ) async {
    await _checkEveryMemberRow(tester, seed: 73204, check: _expectRunnerMeta);
  });

  testWidgets('test_build_runner_meta_property_this_device_reads_online', (
    WidgetTester tester,
  ) async {
    await _checkEveryMemberRow(
      tester,
      seed: 73205,
      check: (_MemberRow memberRow) {
        if (memberRow.isThisDevice && memberRow.runner == null) {
          memberRow.expectShows('Online');
        }
      },
    );
  });

  testWidgets('test_build_runner_meta_property_rows_keep_three_meta_values', (
    WidgetTester tester,
  ) async {
    await _checkEveryMemberRow(
      tester,
      seed: 73206,
      check: (_MemberRow memberRow) {
        final bool hasRunner = memberRow.runner != null;
        final Finder dash = findTextInRow(memberRow.row, _noSlotsText);
        expect(dash, hasRunner ? findsNothing : findsOneWidget);
      },
    );
  });

  testWidgets('test_build_slots_property_only_reached_runners_show_slots', (
    WidgetTester tester,
  ) async {
    await _checkEveryMemberRow(tester, seed: 73207, check: _expectSlots);
  });

  testWidgets('test_build_slots_property_reach_decides_what_is_written', (
    WidgetTester tester,
  ) async {
    await _checkEveryMemberRow(
      tester,
      seed: 73208,
      check: (_MemberRow memberRow) {
        final Runner? runner = memberRow.runner;
        if (runner == null) {
          return;
        }
        final String slots = _describeSlotsByModel(
          runner,
          memberRow.findReach(runner),
        );
        expect(findSlotsInRow(memberRow.row, slots), findsOneWidget);
      },
    );
  });
}
