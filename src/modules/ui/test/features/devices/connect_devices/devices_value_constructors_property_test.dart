import 'dart:math';

import 'package:agent_orchestration/features/devices/connect_devices/devices_screen.dart';
import 'package:agent_orchestration/features/devices/connect_devices/runner_notices.dart';
import 'package:agent_orchestration/features/devices/revoke_device/revoke_device_dialog.dart';
import 'package:agent_orchestration/features/workspaces/choose_devices/add_workspace_device_dialog.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../revoke_device/support/random_names.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/random_device_records.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import 'support/random_devices_page.dart';

RunnerNotices _buildNotices(AppDependencies dependencies) {
  return RunnerNotices(
    deviceRepository: dependencies.deviceRepository,
    runnerRepository: dependencies.runnerRepository,
    workspaceRepository: dependencies.workspaceRepository,
  );
}

List<Type> _listNoticeTypes(List<Widget> notices) {
  return <Type>[for (final Widget notice in notices) notice.runtimeType];
}

List<Object?> _describeRunnerState(AppDependencies dependencies) {
  final AppServerStatus status = dependencies.workspaceRepository
      .findAppServerStatus();
  return <Object?>[
    for (final Runner runner in dependencies.runnerRepository.listRunners())
      runner.deviceId,
    dependencies.runnerRepository.findThisRunnerProblem(),
    dependencies.runnerRepository.findThisDeviceOffers()?.length,
    status.state,
    status.lastConnectedAt,
  ];
}

typedef _OpenedDevicesPage = ({
  AppDependencies dependencies,
  BuildContext context,
});

Future<_OpenedDevicesPage> _openRandomDevicesPage(
  WidgetTester tester,
  Random random,
) async {
  final AppDependencies dependencies = await pumpRandomDevicesPage(
    tester,
    random,
  );
  return (
    dependencies: dependencies,
    context: tester.element(find.byType(DevicesScreen)),
  );
}

Widget _randomAddDialog(Random random) {
  return AddWorkspaceDeviceDialog(
    workspaceName: randomHostileText(random),
    candidates: randomDeviceRecords(random),
  );
}

Widget _randomRevokeDialog(Random random) {
  return RevokeDeviceDialog(
    device: randomDeviceRecord(random, approvedBy: null),
    role: randomHostileText(random),
    workspaceNames: randomHostileText(random),
    lastSeen: randomHostileText(random),
    pairing: randomHostileText(random),
    workspaceLoss: randomOptionalHostileText(random),
    letInLoss: randomOptionalHostileText(random),
    serverChange: randomOptionalHostileText(random),
    stoppedJobs: randomNames(random),
    letIn: randomNames(random),
    letInJobs: randomNames(random),
  );
}

void main() {
  test('test_runner_notices_new_property_keeps_every_repository', () {
    final Random random = seededRandom(74101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildRandomDevicesDependencies(
        random,
      );

      final RunnerNotices notices = _buildNotices(dependencies);

      expect(
        identical(notices.deviceRepository, dependencies.deviceRepository),
        isTrue,
      );
      expect(
        identical(notices.runnerRepository, dependencies.runnerRepository),
        isTrue,
      );
      expect(
        identical(
          notices.workspaceRepository,
          dependencies.workspaceRepository,
        ),
        isTrue,
      );
    }
  });

  testWidgets('test_runner_notices_new_property_twins_build_alike', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(74102);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedDevicesPage page = await _openRandomDevicesPage(
        tester,
        random,
      );

      final List<Widget> first = _buildNotices(page.dependencies)
          .buildNotices(page.context);
      final List<Widget> second = _buildNotices(page.dependencies)
          .buildNotices(page.context);

      expect(_listNoticeTypes(second), _listNoticeTypes(first));
    }
  });

  testWidgets('test_runner_notices_new_property_building_changes_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(74103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedDevicesPage page = await _openRandomDevicesPage(
        tester,
        random,
      );
      final List<Object?> before = _describeRunnerState(page.dependencies);

      _buildNotices(page.dependencies).buildNotices(page.context);

      expect(_describeRunnerState(page.dependencies), before);
    }
  });

  test(
    'test_add_workspace_device_dialog_new_property_no_key_unless_given',
    () {
      final Random random = seededRandom(74104);

      expect(_randomAddDialog(random).key, isNull);
    },
  );

  testWidgets('test_add_workspace_device_dialog_new_property_renders_alone', (
    WidgetTester tester,
  ) async {
    await expectRendersAtRandomWidths(
      tester,
      seed: 74105,
      buildChild: _randomAddDialog,
    );
  });

  test('test_revoke_device_dialog_new_property_no_key_unless_given', () {
    final Random random = seededRandom(74106);

    expect(_randomRevokeDialog(random).key, isNull);
  });

  testWidgets('test_revoke_device_dialog_new_property_renders_alone', (
    WidgetTester tester,
  ) async {
    await expectRendersAtRandomWidths(
      tester,
      seed: 74107,
      buildChild: _randomRevokeDialog,
    );
  });
}
