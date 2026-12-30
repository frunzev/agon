import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:flutter_test/flutter_test.dart';

import 'approvals_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';

const List<StepDefinition<ApprovalsUiWorld>> approvalsAnswerSteps =
    <StepDefinition<ApprovalsUiWorld>>[
      StepDefinition<ApprovalsUiWorld>(
        pattern: 'the agent of {string} asks {string} or {string}',
        handler: _askQuestion,
      ),
      StepDefinition<ApprovalsUiWorld>(
        pattern: 'the user opens the Approvals page',
        handler: _openApprovals,
      ),
      StepDefinition<ApprovalsUiWorld>(
        pattern: 'the agent of {string} gets the answer {string}',
        handler: _checkAnswer,
      ),
      StepDefinition<ApprovalsUiWorld>(
        pattern: 'the question of {string} still waits',
        handler: _checkStillWaits,
      ),
    ];

Future<void> _askQuestion(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String firstChoice, String secondChoice] =
      captures.texts;
  askOnApprovalsPage(
    world,
    title: title,
    choices: <String>[firstChoice, secondChoice],
  );
}

Future<void> _openApprovals(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.tasks.openApprovals();

Future<void> _checkAnswer(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String answer] = captures.texts;
  expectOnlyAnswer(world, title: title, answer: answer);
}

Future<void> _checkStillWaits(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final OpenPersonStep question = world.tasks.live.questions
      .listOpenPersonSteps()
      .single;
  expect(question.runId, identifyLiveRun(captures.texts.single));
  expect(world.tasks.live.questions.givenAnswers, isEmpty);
}

void askOnApprovalsPage(
  ApprovalsUiWorld world, {
  required String title,
  required List<String> choices,
}) {
  final Task task = buildLiveTask(title: title, status: TaskStatus.running);
  world.tasks.tasks.add(task);
  world.tasks.runs.add(buildLiveRun(task, StepStatus.waitingForPerson));
  world.tasks.live.questions.ask(buildLiveQuestion(title, choices: choices));
}

void expectOnlyAnswer(
  ApprovalsUiWorld world, {
  required String title,
  required String answer,
}) {
  expect(world.tasks.live.questions.givenAnswers, <GivenAnswer>[
    (runId: identifyLiveRun(title), answer: answer),
  ]);
}
