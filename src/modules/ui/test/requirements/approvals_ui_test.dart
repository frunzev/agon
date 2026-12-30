import 'dart:math';

import 'package:agent_orchestration/features/tasks/approve_request/approval_dialog.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'approvals_answer_ui_steps.dart';
import 'approvals_ended_work_ui_steps.dart';
import 'approvals_request_ui_steps.dart';
import 'approvals_sleeping_phone_ui_steps.dart';
import 'approvals_told_command_ui_steps.dart';
import 'approvals_ui_steps.dart';
import 'approvals_ui_world.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'page_ui_steps.dart';
import 'pages_ui_steps.dart';
import 'random_runner_literals.dart';
import 'repository_access_ui_steps.dart';
import 'ui_scenarios.dart';

const int _mostChoices = 4;
const int _mostRepositories = 5;
const int _mostAskingTasks = 4;
const Map<AgentAccess, String> _shownAccess = <AgentAccess, String>{
  AgentAccess.readOnly: 'Read only',
  AgentAccess.pushAfterApproval: 'Read and push',
};

typedef Asking = void Function(ApprovalsUiWorld world, String title);

void _askToPush(ApprovalsUiWorld world, String title) {
  world.askToPush(taskTitle: title, branch: title);
}

void _askQuestion(ApprovalsUiWorld world, String title) {
  askOnApprovalsPage(world, title: title, choices: const <String>['main']);
}

void _askWhilePhoneSleeps(ApprovalsUiWorld world, String title) {
  world.askWhilePhoneSleeps(taskTitle: title, branch: title);
}

List<String> _askInSomeTasks(
  ApprovalsUiWorld world, {
  required Random random,
  required Asking ask,
}) {
  final List<String> titles = randomDistinctTexts(
    random,
    count: 1 + random.nextInt(_mostAskingTasks),
    generateText: randomTaskTitle,
  );
  for (final String title in titles) {
    ask(world, title);
  }
  return titles;
}

Future<String> _openApprovalsOfSomeTasks(
  WidgetTester tester, {
  required Random random,
  required Asking ask,
}) async {
  final ApprovalsUiWorld world = ApprovalsUiWorld(tester: tester);
  final List<String> titles = _askInSomeTasks(world, random: random, ask: ask);
  final String openedTitle = pickOne(random, titles);

  await world.tasks.openApprovals();
  return openedTitle;
}

void main() {
  for (final Scenario scenario in selectUiScenarios(approvalsFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<ApprovalsUiWorld>(
        scenario: scenario,
        steps: <ApprovalsUiStep>[
          ...approvalsSteps,
          ...approvalsAnswerSteps,
          ...approvalsRequestSteps,
          ...approvalsToldCommandSteps,
          ...approvalsEndedWorkSteps,
          ...approvalsSleepingPhoneSteps,
          ...repositoryAccessSteps,
          ...listPressSteps<ApprovalsUiWorld>(),
        ],
        world: ApprovalsUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_decide_property_one_tap_saves_the_tapped_decision', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1510101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalDecision decision = pickOne(
        random,
        ApprovalDecision.values,
      );
      final ApprovalsUiWorld world = ApprovalsUiWorld(tester: tester);
      world.askToPush(
        taskTitle: randomTaskTitle(random),
        branch: randomRunnerName(random),
      );
      await world.tasks.openTasks();

      await world.tapInTaskRow(describeDecisionLabel(decision));

      expect(world.askedApproval.decision?.decision, decision);
    }
  });

  testWidgets('test_answer_question_property_sends_the_pressed_choice_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalsUiWorld world = ApprovalsUiWorld(tester: tester);
      final String title = randomTaskTitle(random);
      final List<String> choices = randomDistinctTexts(
        random,
        count: 1 + random.nextInt(_mostChoices),
        generateText: randomRunnerName,
      );
      final String answer = pickOne(random, choices);
      askOnApprovalsPage(world, title: title, choices: choices);
      await world.tasks.openApprovals();

      await pressOn(tester, findPressable(capitalizeFirstLetter(answer)));

      expectOnlyAnswer(world, title: title, answer: answer);
    }
  });

  testWidgets('test_write_answer_property_sends_exactly_the_written_words', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2027101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalsUiWorld world = ApprovalsUiWorld(tester: tester);
      final String title = randomTaskTitle(random);
      final String answer = randomTaskTitle(random);
      askOnApprovalsPage(world, title: title, choices: const <String>['main']);
      await world.tasks.openApprovals();

      await writeAnswerOnCard(tester, answer);
      await pressOn(tester, findPressable('Send'));

      expectOnlyAnswer(world, title: title, answer: answer);
    }
  });

  testWidgets('test_open_request_property_leads_to_the_task_that_asks', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2027102);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String openedTitle = await _openApprovalsOfSomeTasks(
        tester,
        random: random,
        ask: _askToPush,
      );

      await pressEntry(tester, 'Push 1 commit to $openedTitle');

      expect(findPage(openedTitle), findsOneWidget);
      expect(findPressable('Approve push'), findsOneWidget);
    }
  });

  testWidgets('test_open_question_property_leads_to_the_task_that_asks', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2027103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String openedTitle = await _openApprovalsOfSomeTasks(
        tester,
        random: random,
        ask: _askQuestion,
      );

      await pressEntry(tester, '$openedTitle #1');

      expect(findPage(openedTitle), findsOneWidget);
    }
  });

  testWidgets('test_approvals_page_property_only_the_ended_request_goes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2028101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalsUiWorld world = ApprovalsUiWorld(tester: tester);
      final List<String> titles = _askInSomeTasks(
        world,
        random: random,
        ask: _askToPush,
      );
      final String stoppedTitle = pickOne(random, titles);
      await world.tasks.openApprovals();
      expect(readWaitingCount(tester), titles.length);

      await stopWork(world, stoppedTitle);

      expect(readWaitingCount(tester), titles.length - 1);
      for (final String title in titles) {
        final Finder entry = find.text('Push 1 commit to $title');
        expect(entry, title == stoppedTitle ? findsNothing : findsWidgets);
      }
    }
  });

  testWidgets('test_catch_up_property_requests_missed_asleep_show_awake', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2028301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalsUiWorld world = ApprovalsUiWorld(tester: tester);
      await fallAsleep(tester, world.phone);
      final List<String> titles = _askInSomeTasks(
        world,
        random: random,
        ask: _askWhilePhoneSleeps,
      );
      await openTasksOnPhone(world);
      expect(find.text('Approve'), findsNothing);

      await wakePhone(world);

      for (final String title in titles) {
        final Finder request = world.findInTaskRow(
          '$title wants to push to $title',
        );
        expect(request, findsOneWidget);
      }
    }
  });

  testWidgets('test_project_page_property_names_the_access_to_every_repo', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1833601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalsUiWorld world = ApprovalsUiWorld(tester: tester);
      final List<String> paths = randomDistinctTexts(
        random,
        count: 1 + random.nextInt(_mostRepositories),
        generateText: randomRunnerName,
      );
      final Map<String, AgentAccess> accessByPath = <String, AgentAccess>{
        for (final String path in paths)
          'acme/$path': pickOne(random, AgentAccess.values),
      };
      allowInRepositories(world, accessByPath);
      await openProjectOfRepositories(world);

      for (final MapEntry<String, AgentAccess> allowed
          in accessByPath.entries) {
        final String shownAccess = _shownAccess[allowed.value]!;
        expect(findAccessBeside(allowed.key, shownAccess), findsOneWidget);
      }
    }
  });
}
