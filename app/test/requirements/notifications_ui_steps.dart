import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/screens/tasks/task_row_builder.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_notice_card.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/stopping_runner_repository.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'runners_ui_dependencies.dart';
import 'runners_ui_world.dart';

const String _otherTask = 'Fix login';
const String _otherRunner = 'other-pc';

final class NotificationsUiWorld {
  NotificationsUiWorld({required this.tester});

  final WidgetTester tester;
  late LiveTasks live;
  AppNavigation? _navigation;
  late StoppingRunnerRepository _runners;

  bool get isOpen => _navigation != null;

  AppNavigation get navigation => _navigation!;

  Future<void> openJobs({
    String taskTitle = _otherTask,
    String runnerName = _otherRunner,
  }) async {
    final AppDependencies base = buildRunnersUiDependencies(
      runners: <PairedRunner>[(name: runnerName, isOnline: true)],
      tasks: const <RunningTask>[],
    );
    final Task task = buildLiveTask(
      title: taskTitle,
      status: TaskStatus.running,
    );
    live = LiveTasks(base);
    _runners = StoppingRunnerRepository(base.runnerRepository.listRunners());
    _navigation = await pumpAppWithNotices(
      tester,
      size: desktopSize,
      route: const SectionRoute(AppSection.jobs),
      dependencies: replaceRepositories(
        live.install(
          tasks: <Task>[task],
          runs: <Run>[buildLiveRun(task, StepStatus.running)],
        ),
        runnerRepository: _runners,
      ),
    );
  }

  Future<void> stopRunner(String runnerName) async {
    _runners.stop(identifyScenarioRunnerDevice(runnerName));
    await pumpFrames(tester);
  }

  Future<void> startWaiting(String taskTitle) async {
    live.questions.ask(buildLiveQuestion(taskTitle));
    await pumpFrames(tester);
  }

  Finder findNotice(String text) {
    return find.ancestor(
      of: find.textContaining(text),
      matching: find.byType(AppNoticeCard),
    );
  }
}

typedef NotificationsUiStep = StepDefinition<NotificationsUiWorld>;

Future<void> _openSection(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(AppSection.jobs.label, captures.texts.single);
}

Future<void> _startToWait(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openJobs(taskTitle: captures.texts.single);
  await world.startWaiting(captures.texts.single);
}

Future<void> _checkWaitingNotice(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  if (!world.isOpen) {
    await _startToWait(world, captures, table);
  }

  final Finder notice = world.findNotice(captures.texts.single);
  expect(notice, findsOneWidget);
  expect(
    find.descendant(
      of: notice,
      matching: find.textContaining('waits for your answer'),
    ),
    findsOneWidget,
  );
}

Future<void> _openFromNotice(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  await world.tester.tap(
    find.descendant(
      of: world.findNotice(title),
      matching: find.text(answerLabel),
    ),
  );
  await pumpFrames(world.tester);

  expect(world.navigation.currentRoute, TaskRunRoute(identifyLiveRun(title)));
  expect(world.findNotice(title), findsNothing);
}

Future<void> _stopRunner(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openJobs(runnerName: captures.texts.single);
  await world.stopRunner(captures.texts.single);
}

Future<void> _checkRunnerNotice(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  if (!world.isOpen) {
    await _stopRunner(world, captures, table);
  }

  expect(world.findNotice('${captures.texts.single} is out'), findsOneWidget);
}

Future<void> _closeNotice(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(find.byTooltip(closeNoticeLabel));
  await pumpFrames(world.tester);
}

Future<void> _checkStaysAway(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String runnerName = captures.texts.single;
  await world.stopRunner(runnerName);
  world.navigation.openSection(const SectionRoute(AppSection.skills));
  await pumpFrames(world.tester);
  expect(world.findNotice(runnerName), findsNothing);
}

Future<void> _answer(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final OpenPersonStep question = world.live.questions
      .listOpenPersonSteps()
      .single;
  await world.live.questions.answerPersonStep(
    runId: question.runId,
    stepName: question.stepName,
    answer: question.choices.first,
  );
  await pumpFrames(world.tester);
}

Future<void> _checkNoNotice(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(AppNoticeCard), findsNothing);
}

List<NotificationsUiStep> listNotificationsSteps() {
  return const <NotificationsUiStep>[
    NotificationsUiStep(
      pattern: 'the user has the section {string} open',
      handler: _openSection,
    ),
    NotificationsUiStep(
      pattern: 'the agent of {string} starts to wait for an answer',
      handler: _startToWait,
    ),
    NotificationsUiStep(
      pattern: 'the notice opens the task {string}',
      handler: _openFromNotice,
    ),
    NotificationsUiStep(
      pattern: 'the runner {string} stops answering',
      handler: _stopRunner,
    ),
    NotificationsUiStep(
      pattern: 'the user closes the notice',
      handler: _closeNotice,
    ),
    NotificationsUiStep(
      pattern: 'the app does not show it again while {string} stays out',
      handler: _checkStaysAway,
    ),
    NotificationsUiStep(
      pattern: 'the user answers {string}',
      handler: _answer,
    ),
    NotificationsUiStep(
      pattern: 'the notice is gone',
      handler: _checkNoNotice,
    ),
    NotificationsUiStep(
      pattern: 'the app shows a notice that {string} waits for an answer',
      handler: _checkWaitingNotice,
    ),
    NotificationsUiStep(
      pattern: 'the app shows a notice that {string} is out',
      handler: _checkRunnerNotice,
    ),
  ];
}
