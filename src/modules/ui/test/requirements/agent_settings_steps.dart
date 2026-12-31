import 'package:agent_orchestration/features/agents/connect_agent/add_agent_dialog.dart';
import 'package:agent_orchestration/features/agents/connect_agent/agents_section.dart';
import 'package:agent_orchestration/features/agents/connect_agent/login_terminal_panel.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_group.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/container_logins.dart';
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
      subscription: findSubscriptionNamed(agentName),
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

Finder _findAgentGroup(String groupLabel) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is ListGroup && widget.label == groupLabel,
  );
}

List<String> listAgentTitles(WidgetTester tester, String groupLabel) {
  final Finder group = _findAgentGroup(groupLabel);
  if (group.evaluate().isEmpty) {
    return const <String>[];
  }
  final ResponsiveList list =
      tester.widget<ListGroup>(group).list as ResponsiveList;
  return <String>[
    for (final ListRowData row in list.rows) (row.main as ListRowMain).title,
  ];
}

Finder findInAgentGroup(String groupLabel, String text) {
  return find.descendant(
    of: _findAgentGroup(groupLabel),
    matching: find.text(text),
  );
}

void _expectAddedOn(String agentName, String computerName) {
  expect(findInAgentGroup(addedAgentsLabel, agentName), findsOneWidget);
  expect(
    findInAgentGroup(addedAgentsLabel, 'On $computerName'),
    findsOneWidget,
  );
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
  expect(findInAgentGroup(notAddedAgentsLabel, agentName), findsOneWidget);
  expect(findInAgentGroup(addedAgentsLabel, agentName), findsNothing);
}

Future<void> _addAgentHere(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentSubscription added = findSubscriptionNamed(captures.texts.single);
  final ScriptedAgentLoginRepository logins = await openSettingsWithoutLogins(
    world,
  );
  await addThroughSettings(world, logins, added);
}

Future<ScriptedAgentLoginRepository> openSettingsWithoutLogins(
  MainAgentUiWorld world, {
  AgentPlace place = AgentPlace.localProcess,
}) async {
  final DeviceId thisDeviceId = world.dependencies.deviceRepository
      .currentDevice()
      .id;
  final ScriptedAgentLoginRepository logins = ScriptedAgentLoginRepository(
    status: AgentLoginStatus(
      claudeLogin: AgentLoginState.notLoggedIn,
      codexLogin: AgentLoginState.notLoggedIn,
      geminiLogin: AgentLoginState.notLoggedIn,
      containerCredential: null,
      containerLogins: listFirstContainerLogins(),
    ),
  );
  world.replaceDependencies(
    replaceRepositories(
      world.dependencies,
      agentLoginRepository: logins,
      runnerRepository: LoginReportingRunners(
        deviceId: thisDeviceId,
        logins: logins,
        place: place,
      ),
    ),
  );

  await world.openApp(const SectionRoute(AppSection.settings));
  return logins;
}

Future<void> openAddAgentDialog(
  MainAgentUiWorld world,
  AgentSubscription added,
) async {
  final String rowTitle = added.isFirst
      ? added.label
      : describeAnotherAgent(added.agent);
  final int rowIndex = listAgentTitles(
    world.tester,
    notAddedAgentsLabel,
  ).indexOf(rowTitle);
  final Finder addButtons = findInAgentGroup(
    notAddedAgentsLabel,
    addAgentLabel,
  );
  await tapVisible(world.tester, addButtons.at(rowIndex));
  await pumpFrames(world.tester);
  expect(find.text(describeAddAgentTitle(added)), findsOneWidget);
}

Future<void> startToAddThroughSettings(
  MainAgentUiWorld world,
  AgentSubscription added,
) async {
  await openAddAgentDialog(world, added);
  await tapVisible(world.tester, find.text(logInAndAddLabel));
  await pumpFrames(world.tester);
  expect(find.byType(LoginTerminalPanel), findsOneWidget);
}

Future<void> addThroughSettings(
  MainAgentUiWorld world,
  ScriptedAgentLoginRepository logins,
  AgentSubscription added,
) async {
  await startToAddThroughSettings(world, added);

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
