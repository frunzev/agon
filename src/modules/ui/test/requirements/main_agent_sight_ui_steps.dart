import 'package:agent_orchestration/features/agents/talk_with_agon/agon_work_screen.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/agon_sight_checks.dart';
import '../support/app_harness.dart';
import '../support/builder_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'main_agent_workflow_steps.dart';

const int _chatWords = 4000;

const List<MainAgentUiStep> mainAgentSightSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'a long chat with Agon is open in the window the app starts with',
    handler: _openLongChat,
  ),
  MainAgentUiStep(
    pattern: 'Agon adds {int} steps to a new workflow',
    handler: _addSteps,
  ),
  MainAgentUiStep(
    pattern: 'the user sees each of the {int} steps while Agon adds it',
    handler: _checkStepsInSight,
  ),
  MainAgentUiStep(
    pattern: 'Agon writes a text of {int} words into a new task',
    handler: _writeLongTask,
  ),
  MainAgentUiStep(
    pattern: 'the user sees the newest words while Agon writes them',
    handler: _checkNewestWordsInSight,
  ),
];

String _writeWords(int count) => List<String>.filled(count, 'word').join(' ');

List<String> _nameSteps(int count) {
  return <String>[for (int i = 1; i <= count; i += 1) 'Step $i'];
}

Future<void> _openLongChat(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.windowSize = mainWindowShape.size;
  await world.openAgon();
  await world.dependencies.agonRepository.sendMessage(_writeWords(_chatWords));
  await pumpFrames(world.tester);
}

Future<void> _addSteps(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<String> stepNames = _nameSteps(captures.numbers.single);
  world.answerWithActions(<JsonObject>[draftWorkflow(stepNames)]);
  await world.writeToAgon('build a workflow');
}

Future<void> _checkStepsInSight(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String stepName in _nameSteps(captures.numbers.single)) {
    final Finder step = findDiagramNode(stepName);
    await world.pumpUntil(
      () => step.evaluate().isNotEmpty,
      awaited: 'the step $stepName',
    );
    await world.tester.pump();
    expectInSightOfPage(world.tester, step);
  }
  await world.letAgonFinish();
}

Future<void> _writeLongTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonItem project = await world.saveItem(AgonItemKind.project, 'api');
  final JsonObject task = <String, Object?>{
    ...buildAgonTask(
      title: 'Fix login',
      projectId: project.id,
      dependencies: world.dependencies,
    ),
    'details': _writeWords(captures.numbers.single),
  };
  final JsonObject creation = <String, Object?>{
    'command': 'create_task',
    'task': task,
    'start': 'later',
  };
  world.answerWithActions(<JsonObject>[creation]);
  await world.writeToAgon('make a task');
}

Future<void> _checkNewestWordsInSight(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.pumpUntil(
    () => find.byType(AgonWorkScreen).evaluate().isNotEmpty,
    awaited: 'the page Agon works on',
  );
  while (world.navigation.currentRoute is AgonWorkRoute) {
    expectNewestWordsInSight(world.tester);
    await pumpFrames(world.tester);
  }
  await world.letAgonFinish();
}
