import 'dart:math';

import 'package:agent_orchestration/features/tasks/start_task/task_row_builder.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_button_style.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/live_task_world.dart';
import '../../../support/app_harness.dart';
import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import 'random_listed_tasks.dart';
import 'tasks_screen_scene.dart';

const int _largestTaskCount = 4;

List<Task> _randomTasksWith(Random random, TaskStatus status) {
  final int count = 1 + random.nextInt(_largestTaskCount);
  return <Task>[
    for (int index = 0; index < count; index += 1)
      buildLiveTask(
        title: 'Task $index ${randomWordPhrase(random)}'.trim(),
        status: status,
      ),
  ];
}

List<Run> _runEach(List<Task> tasks, StepStatus stepStatus) {
  return <Run>[for (final Task task in tasks) buildLiveRun(task, stepStatus)];
}

TasksScene _buildAskingScene(List<Task> asking) {
  return buildListedScene(
    allTasks: asking,
    runs: _runEach(asking, StepStatus.waitingForPerson),
    approvals: const <ApprovalRequest>[],
    openSteps: <OpenPersonStep>[
      for (final Task task in asking) buildLiveQuestion(task.title),
    ],
  );
}

Future<void> _tapRowButton(
  WidgetTester tester, {
  required Task task,
  required String label,
}) async {
  final Finder button = find.descendant(
    of: findTaskRow(task),
    matching: find.widgetWithText(AppButton, label),
  );
  await tapVisible(tester, button);
  await pumpFrames(tester);
}

void main() {
  testWidgets('test_tasks_screen_try_again_property_restarts_only_its_task', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116207);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<Task> failed = _randomTasksWith(random, TaskStatus.failed);
      final TasksScene scene = buildListedScene(
        allTasks: failed,
        runs: _runEach(failed, StepStatus.failed),
        approvals: const <ApprovalRequest>[],
        openSteps: const <OpenPersonStep>[],
      );
      await openTasksPage(
        tester,
        random: random,
        dependencies: scene.dependencies,
      );
      final Task retried = pickOne(random, failed);

      await _tapRowButton(tester, task: retried, label: tryTaskAgainLabel);

      for (final Task task in failed) {
        final bool isRetried = task.id == retried.id;
        final Run run = scene.tasks.listRuns(task.id).single;
        expect(isRunActive(run), isRetried);
        expect(
          scene.tasks.findTask(task.id).status,
          isRetried ? TaskStatus.running : TaskStatus.failed,
        );
      }
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_tasks_screen_answer_property_opens_the_asking_run', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116208);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<Task> asking = _randomTasksWith(random, TaskStatus.running);
      final TasksScene scene = _buildAskingScene(asking);
      final AppNavigation navigation = await openTasksPage(
        tester,
        random: random,
        dependencies: scene.dependencies,
      );
      final Task answered = pickOne(random, asking);

      await _tapRowButton(tester, task: answered, label: answerLabel);

      expect(
        navigation.currentRoute,
        TaskRunRoute(identifyLiveRun(answered.title)),
      );
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_tasks_screen_answer_property_is_the_main_button_of_its_'
      'row', (WidgetTester tester) async {
    final Random random = seededRandom(116211);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<Task> asking = _randomTasksWith(random, TaskStatus.running);
      await openTasksPage(
        tester,
        random: random,
        dependencies: _buildAskingScene(asking).dependencies,
      );

      final List<AppButton> answers = tester
          .widgetList<AppButton>(find.widgetWithText(AppButton, answerLabel))
          .toList();
      expect(answers, hasLength(asking.length));
      for (final AppButton answer in answers) {
        expect(answer.tone, ButtonTone.primary);
      }
    }
  });
}
