import 'dart:math';

import 'package:agent_orchestration/features/main_window/menu/app_shell.dart';
import 'package:agent_orchestration/features/main_window/menu/side_rail.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/node_json_primitives.dart';
import '../../../shared/bridge/support/random_catalog_json.dart';
import '../../../shared/data/node_backed/support/simulated_device_node.dart';
import '../../../shared/data/node_backed/support/simulated_node_replies.dart';
import '../../../shared/data/node_backed/support/simulated_work_node.dart';
import '../../../shared/data/node_backed/support/unloaded_workspace_repositories.dart';
import '../../../support/app_harness.dart';
import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';

const String _clientWireRole = 'client';

NodeBackedDeviceRepository _buildUnloadedDevices(
  Random random, {
  bool? isInWorkspace,
}) {
  final SimulatedDeviceNode simulated = SimulatedDeviceNode(
    thisDeviceId: randomDeviceIdText(random),
  );
  final WireRecord thisDevice = randomDeviceJson(random);
  thisDevice['id'] = simulated.thisDeviceId;
  thisDevice['role'] = _clientWireRole;
  if (isInWorkspace != null) {
    thisDevice['workspaces'] = <Object?>[
      if (isInWorkspace) randomUuidText(random),
    ];
  }
  simulated.devices[simulated.thisDeviceId] = thisDevice;
  return NodeBackedDeviceRepository(
    channel: buildSimulatedChannel(simulated.answer),
  );
}

PairingOutcome _buildClientOutcome(Random random) {
  return PairingOutcome(
    deviceName: 'device-${random.nextInt(1000)}',
    role: DeviceRole.client,
    workspaceNames: <String>['workspace-${random.nextInt(1000)}'],
    runnerLabels: const <String>[],
    approverName: null,
  );
}

void main() {
  testWidgets('test_app_shell_property_only_a_device_outside_is_told_so', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(3142);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool isInWorkspace = random.nextBool();
      final NodeBackedDeviceRepository devices = _buildUnloadedDevices(
        random,
        isInWorkspace: isInWorkspace,
      );
      final AppDependencies dependencies = replaceRepositories(
        buildDependenciesWithoutTasks(),
        deviceRepository: devices,
        workspaceRepository: buildNeverLoadedWorkspaces(),
      );
      await pumpApp(
        tester,
        size: random.nextBool() ? desktopSize : phoneSize,
        route: const SectionRoute(AppSection.tasks),
        dependencies: dependencies,
      );
      expect(find.text(accountLoadingText), findsOneWidget);

      final Future<void> loading = devices.load();
      await pumpFrames(tester);
      await loading;
      await pumpFrames(tester);

      expect(tester.takeException(), isNull);
      final Finder advice = find.text(
        describeAddingFromElsewhere(devices.currentDevice().name),
      );
      expect(advice, isInWorkspace ? findsNothing : findsOneWidget);
      expect(
        find.text(accountLoadingText),
        isInWorkspace ? findsOneWidget : findsNothing,
      );
    }
  });

  testWidgets('test_app_shell_property_setup_exit_waits_for_this_device', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(3141);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final NodeBackedDeviceRepository devices = _buildUnloadedDevices(random);
      final AppDependencies dependencies = replaceRepositories(
        buildDependenciesWithoutTasks(),
        deviceRepository: devices,
      );
      await pumpApp(
        tester,
        size: desktopSize,
        route: PairingDoneRoute(_buildClientOutcome(random)),
        dependencies: dependencies,
      );

      await tapVisible(tester, find.text('Done'));
      await pumpFrames(tester);
      expect(tester.takeException(), isNull);
      expect(find.text(accountLoadingText), findsOneWidget);

      final Future<void> loading = devices.load();
      await pumpFrames(tester);
      await loading;
      await pumpFrames(tester);
      expect(tester.takeException(), isNull);
      expect(find.text(accountLoadingText), findsNothing);
      expect(find.byType(SideRail), findsOneWidget);
    }
  });
}
