import 'package:agent_orchestration/features/agents/run_agent/runner_problem_banner.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/runner_pages.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';
import 'runner_page_ui_steps.dart';

const String missingSandboxProblem =
    'The sandbox of the agents is not set up yet. Set up the sandbox once, '
    'then agents can work in it.';
const MainAgentUiStep missingSandboxStep = MainAgentUiStep(
  pattern: 'the sandbox is not set up on this computer',
  handler: _missSandbox,
);
const AppRoute _thisRunnerPage = RunnerDetailRoute(thisRunnerDeviceId);

Future<void> _missSandbox(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  offerPlaces(world, sandboxOnlyPlaces, problem: missingSandboxProblem);
}

Future<void> _openThisRunner(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(_thisRunnerPage);
}

Future<void> _checkOffersSetUp(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findPressable(captures.texts.single), findsWidgets);
}

Future<void> _askForSandbox(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.answerWithActions(<JsonObject>[
    <String, Object?>{'command': 'build_runner_image'},
  ]);
  await world.openApp(_thisRunnerPage);
  await world.openAgon();
  await world.writeToAgon('set up the sandbox');
  await world.letAgonFinish();
}

Future<void> _checkNoProblem(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.dependencies.runnerRepository.findThisRunnerProblem(), isNull);
  expect(find.byType(RunnerProblemBanner), findsNothing);
}

List<MainAgentUiStep> listMainAgentSandboxSteps() {
  return const <MainAgentUiStep>[
    missingSandboxStep,
    MainAgentUiStep(
      pattern: 'the user opens the runner of this computer',
      handler: _openThisRunner,
    ),
    MainAgentUiStep(
      pattern: 'the page offers {string}',
      handler: _checkOffersSetUp,
    ),
    MainAgentUiStep(
      pattern: 'the user asks Agon to set up the sandbox',
      handler: _askForSandbox,
    ),
    MainAgentUiStep(
      pattern: 'the runner of this computer has no problem any more',
      handler: _checkNoProblem,
    ),
  ];
}
