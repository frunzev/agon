import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_moments.dart';
import '../support/run_copies.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'workflows_ui_world.dart';

const List<StepDefinition<WorkflowsUiWorld>>
workflowRoundSteps = <StepDefinition<WorkflowsUiWorld>>[
  StepDefinition<WorkflowsUiWorld>(
    pattern:
        'the step {string} of the task {string} asks the user for '
        '{string} or {string}',
    handler: _askUser,
  ),
  StepDefinition<WorkflowsUiWorld>(
    pattern: 'the step {string} of the task {string} gets the answer {string}',
    handler: _checkAnswer,
  ),
  StepDefinition<WorkflowsUiWorld>(
    pattern:
        '{string} of the task {string} sent {string} back {int} times, '
        'its limit',
    handler: _reachLimit,
  ),
  StepDefinition<WorkflowsUiWorld>(
    pattern: '{string} of the task {string} gave {string} and then {string}',
    handler: _finishRounds,
  ),
];

Future<void> _askUser(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String stepName, String title, ...List<String> choices] =
      captures.texts;
  askUserInStep(world, stepName: stepName, title: title, choices: choices);
}

Future<void> _checkAnswer(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [_, String title, String answer] = captures.texts;
  expect(world.live.questions.givenAnswers, <GivenAnswer>[
    (runId: identifyLiveRun(title), answer: answer),
  ]);
}

Future<void> _reachLimit(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String source, String title, String target] = captures.texts;
  reachRoundLimit(
    world,
    title: title,
    source: source,
    target: target,
    roundLimit: captures.numbers.single,
  );
}

Future<void> _finishRounds(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String stepName, String title, ...List<String> roundResults] =
      captures.texts;
  finishRounds(
    world,
    title: title,
    stepName: stepName,
    roundResults: roundResults,
  );
}

void askUserInStep(
  WorkflowsUiWorld world, {
  required String stepName,
  required String title,
  required List<String> choices,
}) {
  final Task task = buildLiveTask(title: title, status: TaskStatus.running);
  _showRun(
    world,
    task: task,
    run: buildLiveRun(task, StepStatus.waitingForPerson),
  );
  world.live.questions.ask(
    buildLiveQuestion(title, stepName: stepName, choices: choices),
  );
}

void reachRoundLimit(
  WorkflowsUiWorld world, {
  required String title,
  required String source,
  required String target,
  required int roundLimit,
}) {
  final List<String?> roundResults = List<String?>.filled(roundLimit, null);
  final Task task = buildLiveTask(title: title, status: TaskStatus.done);
  final Run finishedRun = _finishRun(task, <RunStep>[
    _buildRepeatedStep(target, roundResults),
    _buildRepeatedStep(source, roundResults),
  ]);
  _showRun(
    world,
    task: task,
    run: copyRunWithNotes(finishedRun, <RunNote>[
      RunNote(
        at: galleryNow,
        text: '$source → $target reached its limit of $roundLimit rounds',
      ),
      RunNote(
        at: galleryNow,
        text: 'Nothing else follows $source, so the run finished',
      ),
    ]),
  );
}

void finishRounds(
  WorkflowsUiWorld world, {
  required String title,
  required String stepName,
  required List<String> roundResults,
}) {
  final Task task = buildLiveTask(title: title, status: TaskStatus.done);
  final RunStep repeatedStep = _buildRepeatedStep(stepName, roundResults);
  _showRun(world, task: task, run: _finishRun(task, <RunStep>[repeatedStep]));
}

Run _finishRun(Task task, List<RunStep> steps) {
  return buildLiveRun(task, StepStatus.done).withProgress(
    nextStatus: RunStatus.done,
    nextSteps: steps,
    nextFinishedAt: galleryNow,
  );
}

void _showRun(WorkflowsUiWorld world, {required Task task, required Run run}) {
  world.app.replaceDependencies(
    world.live.install(tasks: <Task>[task], runs: <Run>[run]),
  );
}

RunStep _buildRepeatedStep(String name, List<String?> roundResults) {
  return RunStep(
    name: name,
    agentId: null,
    runner: null,
    status: StepStatus.done,
    startedAt: galleryNow,
    finishedAt: galleryNow,
    result: null,
    outcome: null,
    loopSource: null,
    earlierRounds: <EarlierRound>[
      for (final String? roundResult in roundResults)
        EarlierRound(
          status: StepStatus.done,
          startedAt: galleryNow,
          finishedAt: galleryNow,
          result: roundResult,
          outcome: null,
        ),
    ],
  );
}
