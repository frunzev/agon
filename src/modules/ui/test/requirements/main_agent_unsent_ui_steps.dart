import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const String silentServerProblem = 'the app server does not answer';
const AppRoute pageWithoutTryAgain = SectionRoute(AppSection.rules);

const List<MainAgentUiStep> mainAgentUnsentSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'the app server does not answer',
    handler: _silenceAppServer,
  ),
  MainAgentUiStep(
    pattern: 'the app server answers again',
    handler: _reachAppServer,
  ),
  MainAgentUiStep(
    pattern: 'the message box of Agon is empty',
    handler: _checkEmptyBox,
  ),
];

Future<void> _silenceAppServer(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.sendingProblem = silentServerProblem;
  await world.openApp(pageWithoutTryAgain);
}

Future<void> _reachAppServer(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.sendingProblem = null;
}

Future<void> _checkEmptyBox(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.navigation.agonMessage.text, isEmpty);
}
