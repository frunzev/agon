import 'package:agent_orchestration/features/main_window/notices/app_notice_card.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row_builder.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'notifications_ui_world.dart';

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
  if (!world.isOpen) {
    await world.openJobs(runnerName: captures.texts.single);
  }
  await world.stopRunner(captures.texts.single);
}

Future<void> _workBesideFreeRunner(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openJobs(
    runnerName: captures.texts[0],
    taskTitle: captures.texts[1],
    freeRunnerNames: <String>[captures.texts[2]],
  );
}

Future<void> _workAlone(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openJobs(
    runnerName: captures.texts[0],
    taskTitle: captures.texts[1],
  );
}

Future<void> _checkNoticeSays(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.findNotice(captures.texts.single), findsOneWidget);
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

Future<void> _pointAtNotice(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.pointer = await world.tester.createGesture(
    kind: PointerDeviceKind.mouse,
  );
  await world.pointer.addPointer(location: Offset.zero);
  await world.pointer.moveTo(
    world.tester.getCenter(find.byType(AppNoticeCard)),
  );
  await world.tester.pump();
}

Future<void> _waitEightSeconds(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.waitForNoticeTime();
}

Future<void> _checkLeavesAfterPointer(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.pointer.moveTo(Offset.zero);
  await world.tester.pump();
  expect(find.byType(AppNoticeCard), findsOneWidget);

  await world.waitForNoticeTime();
  expect(find.byType(AppNoticeCard), findsNothing);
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
      pattern: '{string} works on {string} and {string} is free',
      handler: _workBesideFreeRunner,
    ),
    NotificationsUiStep(
      pattern: '{string} works on {string} and no other runner is paired',
      handler: _workAlone,
    ),
    NotificationsUiStep(
      pattern: 'the notice says {string}',
      handler: _checkNoticeSays,
    ),
    NotificationsUiStep(
      pattern: 'the user closes the notice',
      handler: _closeNotice,
    ),
    NotificationsUiStep(
      pattern: 'the pointer is over the notice',
      handler: _pointAtNotice,
    ),
    NotificationsUiStep(
      pattern: 'eight seconds pass',
      handler: _waitEightSeconds,
    ),
    NotificationsUiStep(
      pattern: 'the notice leaves eight seconds after the pointer left it',
      handler: _checkLeavesAfterPointer,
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
