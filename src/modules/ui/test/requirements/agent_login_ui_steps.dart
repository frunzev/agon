import 'package:agent_orchestration/features/agents/connect_agent/add_agent_dialog.dart';
import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/features/agents/connect_agent/login_terminal_panel.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/material.dart' hide DataTable;
import 'package:flutter_test/flutter_test.dart';

import 'agent_choice_ui_dependencies.dart';
import 'agent_settings_steps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';
import 'runner_page_ui_steps.dart';

const List<MainAgentUiStep> agentLoginSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'the user sends {string} to the login',
    handler: _sendToLogin,
  ),
  MainAgentUiStep(
    pattern: 'the login shows {string}',
    handler: _checkLoginShows,
  ),
  MainAgentUiStep(
    pattern: 'agents can run on this computer and on {string}',
    handler: _runAgentsHereAndOn,
  ),
  MainAgentUiStep(
    pattern: 'the user wants to add {string}',
    handler: _openAddDialog,
  ),
  MainAgentUiStep(
    pattern: 'the user picks the computer {string}',
    handler: _pickComputer,
  ),
  MainAgentUiStep(
    pattern: 'the user cannot log in here',
    handler: _checkNoLoginHere,
  ),
];

Finder _findInLogin(Finder matching) {
  return find.descendant(
    of: find.byType(LoginTerminalPanel),
    matching: matching,
  );
}

Future<void> _sendToLogin(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.enterText(
    _findInLogin(find.byType(TextField)),
    captures.texts.single,
  );
  await pressOn(world.tester, _findInLogin(findPressable(sendLabel)));
}

Future<void> _checkLoginShows(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder line = find.textContaining(
    captures.texts.single,
    findRichText: true,
  );
  expect(_findInLogin(line), findsOneWidget);
}

Future<void> _runAgentsHereAndOn(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  offerPlaces(world, const <AgentPlace>[AgentPlace.localProcess]);
  final Runner otherRunner = world.dependencies.runnerRepository.findRunner(
    findNamedDevice(world.dependencies, captures.texts.single).id,
  );
  expect(otherRunner.online, isTrue);
}

Future<void> _openAddDialog(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(const SectionRoute(AppSection.settings));
  await openAddAgentDialog(
    world,
    findSubscriptionNamed(captures.texts.single),
  );
}

Future<void> _pickComputer(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  final Finder computer = find.descendant(
    of: find.byType(AddAgentDialog),
    matching: find.text(captures.texts.single),
  );
  return pressOn(world.tester, computer);
}

Future<void> _checkNoLoginHere(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppButton logIn = world.tester.widget<AppButton>(
    findPressable(logInAndAddLabel),
  );
  expect(logIn.onPressed, isNull);
}
