import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_identifiers.dart';
import '../support/gallery/gallery_moments.dart';
import '../support/run_copies.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'workflows_ui_world.dart';

const DeviceId _agentRunner = GalleryDeviceIds.officeServer;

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
        '{string} of the task {string} said {string} before the user '
        'answered {string}',
    handler: _answerLastStep,
  ),
  StepDefinition<WorkflowsUiWorld>(
    pattern:
        '{string} of the task {string} said {string} before {string} said '
        '{string} and asked the user',
    handler: _askAfterAnotherAgent,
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

Future<void> _answerLastStep(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String agentName, String title, String words, String personStep] =
      captures.texts;
  final Task task = buildLiveTask(title: title, status: TaskStatus.done);
  final Run finishedRun = _finishRun(task, <RunStep>[
    _buildAgentStep(agentName, const <String?>[]),
    placeStepOnRunner(_buildAgentStep(personStep, const <String?>[]), null),
  ]);
  _showRun(
    world,
    task: task,
    run: copyRunWithLog(finishedRun, <LogLine>[_say(agentName, words)]),
  );
}

Future<void> _askAfterAnotherAgent(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [
    String firstAgent,
    String title,
    String firstWords,
    String askingAgent,
    String askingWords,
  ] = captures.texts;
  final Task task = buildLiveTask(title: title, status: TaskStatus.running);
  final RunStep askingStep = rescheduleStep(
    template: _buildAgentStep(askingAgent, const <String?>[]),
    status: StepStatus.waitingForPerson,
    startedAt: galleryNow,
    finishedAt: null,
  );
  final Run askingRun = buildLiveRun(task, StepStatus.waitingForPerson)
      .withProgress(
        nextStatus: RunStatus.running,
        nextSteps: <RunStep>[
          _buildAgentStep(firstAgent, const <String?>[]),
          askingStep,
        ],
        nextFinishedAt: null,
      );
  _showRun(
    world,
    task: task,
    run: copyRunWithLog(askingRun, <LogLine>[
      _say(firstAgent, firstWords),
      _say(askingAgent, askingWords),
    ]),
  );
  world.live.questions.ask(buildLiveQuestion(title, stepName: askingAgent));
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
    _buildAgentStep(target, roundResults),
    _buildAgentStep(source, roundResults),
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
  final RunStep repeatedStep = _buildAgentStep(stepName, roundResults);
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

LogLine _say(String agentName, String words) {
  return LogLine(
    at: galleryNow,
    stepName: agentName,
    text: 'Said: $words',
    isError: false,
    toolActivity: null,
  );
}

RunStep _buildAgentStep(String name, List<String?> earlierResults) {
  return RunStep(
    name: name,
    agentId: null,
    runner: _agentRunner,
    status: StepStatus.done,
    startedAt: galleryNow,
    finishedAt: galleryNow,
    result: null,
    outcome: null,
    loopSource: null,
    earlierRounds: <EarlierRound>[
      for (final String? earlierResult in earlierResults)
        EarlierRound(
          status: StepStatus.done,
          startedAt: galleryNow,
          finishedAt: galleryNow,
          result: earlierResult,
          outcome: null,
        ),
    ],
  );
}
