import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/devices/connect_devices/support/random_devices_page.dart';
import '../support/app_harness.dart';
import '../support/runner_memberships.dart';
import '../support/server_group_repositories.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'runner_page_ui_steps.dart';
import 'runners_ui_world.dart';

const List<StepDefinition<RunnersUiWorld>> runnerServerSteps =
    <StepDefinition<RunnersUiWorld>>[
      StepDefinition<RunnersUiWorld>(
        pattern: 'the app server cannot be reached',
        handler: _loseServer,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'the app server on {string} cannot be reached',
        handler: _loseServerOnDevice,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'the app server is reached again',
        handler: _checkServerReached,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'the user has no runner',
        handler: _removeRunners,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'the runner {string} answers on its direct link',
        handler: _answerDirectly,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'the runner {string} does not answer on its direct link',
        handler: _stopAnswering,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'the runner {string} shows {string}',
        handler: _checkRunnerState,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'the device {string} shows {string}',
        handler: _checkDeviceState,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'the slots of {string} are shown as {string}',
        handler: _checkSlots,
      ),
    ];

Future<void> _loseServer(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.app.replaceDependencies(buildDependenciesWithServerDown());
}

Future<void> _loseServerOnDevice(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final DeviceId serverDeviceId = findNamedDevice(
    world.app.dependencies,
    captures.texts.single,
  ).id;
  world.app.windowSize = phoneSize;
  world.app.replaceDependencies(
    buildDependenciesWithServerDown(serverDeviceId: serverDeviceId),
  );
}

Future<void> _checkServerReached(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppServerStatus status = world.app.dependencies.workspaceRepository
      .findAppServerStatus();
  expect(status.state, AppServerState.online);
}

Future<void> _removeRunners(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  pairOnlyRunners(world, const <Runner>[]);
}

Future<void> _answerDirectly(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final DeviceId runnerId = _findRunnerId(world, captures.texts.single);
  answerOnlyFrom(world, <DeviceId>{..._listAnsweringDevices(world), runnerId});
}

Future<void> _stopAnswering(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final DeviceId runnerId = _findRunnerId(world, captures.texts.single);
  answerOnlyFrom(world, <DeviceId>{
    for (final DeviceId deviceId in _listAnsweringDevices(world))
      if (deviceId != runnerId) deviceId,
  });
}

Future<void> _checkRunnerState(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String runnerName, String state] = captures.texts;
  final Finder row = findRunnerRow(world, runnerName);
  expect(findTextInRow(row, state), findsOneWidget);
}

Future<void> _checkDeviceState(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String deviceName, String state] = captures.texts;
  final DeviceId deviceId = findNamedDevice(
    world.app.dependencies,
    deviceName,
  ).id;
  final Finder row = findSectionRow(allDevicesSectionTitle, deviceId);
  expect(findTextInRow(row, state), findsOneWidget);
}

Future<void> _checkSlots(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String runnerName, String slots] = captures.texts;
  final Finder row = findRunnerRow(world, runnerName);
  expect(findSlotsInRow(row, slots), findsOneWidget);
}

DeviceId _findRunnerId(RunnersUiWorld world, String runnerName) {
  return findPageRunner(world, runnerName).deviceId;
}

Set<DeviceId> _listAnsweringDevices(RunnersUiWorld world) {
  return world.app.dependencies.workspaceRepository
      .findAppServerStatus()
      .answeringDevices;
}

void answerOnlyFrom(RunnersUiWorld world, Set<DeviceId> answeringDevices) {
  world.app.windowSize = phoneSize;
  world.app.replaceDependencies(
    buildDependenciesWithServerDown(answeringDevices: answeringDevices),
  );
}

void pairOnlyRunners(RunnersUiWorld world, List<Runner> runners) {
  world.app.replaceDependencies(
    replaceRepositories(
      world.app.dependencies,
      runnerRepository: buildMemberRunnerRepository(
        runners: runners,
        offers: null,
        problem: null,
      ),
    ),
  );
}

Finder findRunnerRow(RunnersUiWorld world, String runnerName) {
  return findSectionRow(
    workspaceSectionTitle,
    _findRunnerId(world, runnerName),
  );
}
