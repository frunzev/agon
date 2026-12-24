import 'package:agent_orchestration/data/models/agent_login.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/screens/runners/login_terminal_panel.dart';
import 'package:agent_orchestration/screens/settings.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/lists/list_group.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/login_reporting_runners.dart';
import '../support/scripted_agent_login_repository.dart';
import 'agent_choice_ui_dependencies.dart';
import 'agent_runner_choice_steps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const List<MainAgentUiStep> agentSettingsSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: '{string} is logged in on {string}',
    handler: _logInOnRunner,
  ),
  MainAgentUiStep(
    pattern: 'the user opens the agents in Settings',
    handler: _openAgentSettings,
  ),
  MainAgentUiStep(
    pattern: '{string} is listed as added on {string}',
    handler: _checkAddedOn,
  ),
  MainAgentUiStep(
    pattern: '{string} is listed as not added',
    handler: _checkNotAdded,
  ),
  MainAgentUiStep(
    pattern: 'the user adds {string} on this computer and logs in',
    handler: _addAgentHere,
  ),
  MainAgentUiStep(
    pattern: '{string} is listed as added on this computer',
    handler: _checkAddedHere,
  ),
];

Future<void> _logInOnRunner(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String agentName, String runnerName] = captures.texts;
  pairRunners(world, <String>[runnerName]);
  world.replaceDependencies(
    reportLoginState(
      dependencies: world.dependencies,
      agent: findOfferNamed(agentName).agent,
      state: AgentLoginState.loggedIn,
    ),
  );
}

Future<void> _openAgentSettings(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(const SectionRoute(AppSection.settings));
}

Finder _findInGroup(String groupLabel, String text) {
  return find.descendant(
    of: find.byWidgetPredicate(
      (Widget widget) => widget is ListGroup && widget.label == groupLabel,
    ),
    matching: find.text(text),
  );
}

void _expectAddedOn(String agentName, String computerName) {
  expect(_findInGroup(addedAgentsLabel, agentName), findsOneWidget);
  expect(_findInGroup(addedAgentsLabel, 'On $computerName'), findsOneWidget);
}

Future<void> _checkAddedOn(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String agentName, String runnerName] = captures.texts;
  _expectAddedOn(agentName, runnerName);
}

Future<void> _checkNotAdded(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String agentName = captures.texts.single;
  expect(_findInGroup(notAddedAgentsLabel, agentName), findsOneWidget);
  expect(_findInGroup(addedAgentsLabel, agentName), findsNothing);
}

Future<void> _addAgentHere(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentKind agent = findOfferNamed(captures.texts.single).agent;
  final DeviceId thisDeviceId = world.dependencies.deviceRepository
      .currentDevice()
      .id;
  final ScriptedAgentLoginRepository logins = ScriptedAgentLoginRepository(
    status: const AgentLoginStatus(
      claudeLogin: AgentLoginState.notLoggedIn,
      codexLogin: AgentLoginState.notLoggedIn,
      geminiLogin: AgentLoginState.notLoggedIn,
      containerCredential: null,
    ),
  );
  world.replaceDependencies(
    replaceRepositories(
      world.dependencies,
      agentLoginRepository: logins,
      runnerRepository: LoginReportingRunners(
        deviceId: thisDeviceId,
        logins: logins,
      ),
    ),
  );

  await world.openApp(const SectionRoute(AppSection.settings));
  final Finder addButtons = _findInGroup(notAddedAgentsLabel, addAgentLabel);
  await tapVisible(world.tester, addButtons.at(agent.index));
  await pumpFrames(world.tester);
  expect(find.text(describeAddAgentTitle(agent)), findsOneWidget);
  await tapVisible(world.tester, find.text(logInAndAddLabel));
  await pumpFrames(world.tester);
  expect(find.byType(LoginTerminalPanel), findsOneWidget);

  await logins.finishLogin();
  await pumpFrames(world.tester);
  expect(find.byType(AddAgentDialog), findsNothing);
}

Future<void> _checkAddedHere(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String thisComputerName = world.dependencies.deviceRepository
      .currentDevice()
      .name;
  _expectAddedOn(captures.texts.single, thisComputerName);
}
