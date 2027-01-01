import 'package:agent_orchestration/features/devices/connect_devices/devices_screen.dart';
import 'package:agent_orchestration/features/workspaces/choose_devices/slots_indicator.dart';
import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/runner_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/runner_pages.dart';
import '../support/workspace_device_finders.dart';
import 'support/real_stack.dart';
import 'support/stack_navigation.dart';
import 'support/stack_node_reads.dart';
import 'support/stack_waiting.dart';

const String _preparedImage = 'agon-agents:sandbox-1';
const String _runnerLabel = 'mac';
const Set<AgentPlace> _onlySandbox = <AgentPlace>{AgentPlace.container};

node.RunnerSettings _sandboxRunner() {
  return node.RunnerSettings(
    labels: const <String>[_runnerLabel],
    slotCapacity: 1,
    sandbox: node.ContainerSandbox(
      image: _preparedImage,
      allowedHosts: const <String>[],
    ),
    cloneUrlTemplate: null,
    passedEnvironment: const <String>[],
  );
}

Finder _findOnDevicesPage(Finder finder) {
  return find.descendant(of: find.byType(DevicesScreen), matching: finder);
}

Future<node.RunnersView> _listNodeRunners(RealStack stack) {
  return stack.channel.execute(
    node.ListRunnersCommand(workspaceId: stack.homeWorkspaceId),
  );
}

Set<AgentPlace> _offeredPlaces(node.RunnersView runners) {
  return <AgentPlace>{
    for (final node.PlaceOffer offer
        in runners.thisDeviceOffers ?? const <node.PlaceOffer>[])
      offer.place,
  };
}

Future<bool> _isReadyIn(RealStack stack, Set<AgentPlace> places) async {
  final node.RunnerView? runner = await findNodeRunner(
    stack: stack,
    deviceName: appDeviceName,
  );
  final node.RunnersView runners = await _listNodeRunners(stack);
  return runner != null &&
      runner.runner.online &&
      setEquals(_offeredPlaces(runners), places);
}

Future<bool> _isBlockedInSandbox(RealStack stack) async {
  final node.RunnersView runners = await _listNodeRunners(stack);
  return runners.thisDeviceProblem != null &&
      setEquals(_offeredPlaces(runners), _onlySandbox);
}

Future<void> _waitForSwitch(WidgetTester tester, {required bool isOn}) {
  return waitUntilTrue(
    tester,
    description: 'the sandbox to be ${isOn ? 'on' : 'off'}',
    isReached: () => findSandboxSwitch(tester) == isOn,
  );
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_runner_place_property_agents_leave_the_sandbox_only_after_a_yes',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openAsHostingRunner(
        tester,
        runner: _sandboxRunner(),
        isSandboxSetUp: false,
      );
      await askNode(tester, stack.server.stop);
      await openDevices(tester);
      final Finder problemTitle = _findOnDevicesPage(
        find.text(runnerProblemTitle),
      );
      await waitUntilShown(tester, problemTitle);
      expect(await askNode(tester, () => _isBlockedInSandbox(stack)), isTrue);

      await _waitForSwitch(tester, isOn: true);

      await tapSandboxSwitch(tester);
      await tapWhenShown(tester, find.text(keepSandboxOnLabel));
      await waitUntilGone(tester, find.text(turnSandboxOffTitle));
      expect(await askNode(tester, () => _isBlockedInSandbox(stack)), isTrue);

      await tapSandboxSwitch(tester);
      await tapWhenShown(tester, find.text(turnSandboxOffLabel));
      await waitUntilNodeAgrees(
        tester,
        description: 'this computer offering both places',
        check: () => _isReadyIn(stack, AgentPlace.values.toSet()),
      );
      await tapAndWait(
        tester,
        findWorkspaceDevice(
          workspaceName: homeWorkspaceName,
          deviceName: appDeviceName,
        ),
        expected: findPageTitle(appDeviceName),
      );
      await waitUntilGone(tester, find.byType(DevicesScreen));
      await _waitForSwitch(tester, isOn: false);
      await waitUntilShown(tester, find.text(sandboxOffTitle));

      await tapSandboxSwitch(tester);
      await waitUntilNodeAgrees(
        tester,
        description: 'this computer blocked in the sandbox again',
        check: () => _isBlockedInSandbox(stack),
      );
      await _waitForSwitch(tester, isOn: true);

      await tapWhenShown(tester, find.text(setUpSandboxLabel).first);
      await waitUntilNodeAgrees(
        tester,
        description: 'the sandbox to be set up',
        check: () => _isReadyIn(stack, _onlySandbox),
      );
      await openDevices(tester);
      await waitUntilGone(tester, problemTitle);
      await waitUntilShown(
        tester,
        _findOnDevicesPage(find.byType(SlotsIndicator)),
      );
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
