import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_retry_button.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_run_screen.dart';
import 'package:agent_orchestration/shared/chat/decision_card.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/approval_decision_taps.dart';
import '../../../support/chat_composer_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_chat.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_run_logs.dart';
import '../../../support/gallery/gallery_runs.dart';
import '../../../support/person_step_dependencies.dart';
import '../../../support/random_inputs.dart';
import '../../../support/recording_native_windows.dart';
import '../../../support/run_step_choosing.dart';
import '../../../support/run_window_harness.dart';

const TaskRunRoute _releaseRunRoute = TaskRunRoute(GalleryRunIds.release42);

Future<AppNavigation> _pumpReleaseWindow(
  WidgetTester tester,
  AppDependencies dependencies,
) {
  return pumpRunWindow(
    tester,
    runId: GalleryRunIds.release42,
    dependencies: dependencies,
    onTopSwitch: RecordingOnTopSwitch(),
  );
}

void main() {
  testWidgets('test_run_window_screen_property_chat_is_here_and_sends', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9201);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildDependenciesWithConversation(
        galleryConversationAwaitingApproval,
        runId: GalleryRunIds.release42,
      );
      final AppNavigation navigation = await _pumpReleaseWindow(
        tester,
        dependencies,
      );
      final String message = '${randomWordPhrase(random)} $i'.trim();

      await tester.enterText(find.byType(TextField), message);
      await pumpFrames(tester);
      await tester.tap(findSendButton());
      await pumpFrames(tester);

      final Conversation conversation = dependencies.chatRepository
          .findConversation(GalleryRunIds.release42);
      expect(navigation.currentRoute, _releaseRunRoute);
      expect(find.byType(TaskRunScreen), findsOneWidget);
      expect(conversation.messages.last.text, message);
      expect(find.text(message), findsOneWidget);
    }
  });

  testWidgets('test_run_window_screen_property_choosing_steps_stays_here', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9202);
    final AppNavigation navigation = await _pumpReleaseWindow(
      tester,
      buildDependenciesWithConversation(
        galleryConversationAwaitingApproval,
        runId: GalleryRunIds.release42,
      ),
    );
    final int visits = 1 + random.nextInt(widgetPropertyIterations);

    for (int visit = 0; visit < visits; visit += 1) {
      await showRunStep(tester, galleryPlanStepName);

      expect(navigation.routes, const <AppRoute>[_releaseRunRoute]);
      expect(find.byType(TaskRunScreen), findsOneWidget);
    }
  });

  testWidgets('test_run_window_screen_property_one_tap_decides_here', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9203);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalDecision decision = pickOne(
        random,
        ApprovalDecision.values,
      );
      final AppDependencies dependencies = buildGalleryDependencies();
      await _pumpReleaseWindow(tester, dependencies);
      expect(find.byType(DecisionCard), findsOneWidget);

      await tapApprovalDecision(tester, decision);

      expectReleasePushDecided(dependencies, decision);
    }
  });

  testWidgets('test_run_window_screen_property_arrivals_ask_on_any_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9204);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeApprovalRepository approvals = FakeApprovalRepository(
        approvals: const <ApprovalRequest>[],
      );
      final AppDependencies dependencies = replaceRepositories(
        buildDependenciesWithConversation(
          galleryConversationAwaitingApproval,
          runId: GalleryRunIds.release42,
        ),
        approvalRepository: approvals,
      );
      await _pumpReleaseWindow(tester, dependencies);
      final bool isOnPlanStep = random.nextBool();
      if (isOnPlanStep) {
        await showRunStep(tester, galleryPlanStepName);
      }
      final ApprovalDecision decision = pickOne(
        random,
        ApprovalDecision.values,
      );

      approvals.raiseApproval(_askToPush(GalleryRunIds.release41, i));
      await pumpFrames(tester);
      expect(find.byType(DecisionCard), findsNothing);
      approvals.raiseApproval(_askToPush(GalleryRunIds.release42, i));
      await pumpFrames(tester);
      expect(find.byType(DecisionCard), findsOneWidget);
      await tapApprovalDecision(tester, decision);

      final ApprovalRequest decided = approvals.listApprovals().last;
      expect(decided.decision?.decision, decision);
      expect(approvals.listPendingApprovals(), hasLength(1));
      expect(find.byType(DecisionCard), findsNothing);
      expect(find.byType(TaskRunScreen), findsOneWidget);
    }
  });

  testWidgets('test_run_window_screen_property_answer_buttons_answer', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9205);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = removeApprovals(
        buildDependenciesWithQuestion(notes: const <RunNote>[]),
      );
      await _pumpReleaseWindow(tester, dependencies);
      final String choice = pickOne(random, questionChoices);

      await tester.ensureVisible(
        find.widgetWithText(AppButton, capitalizeFirstLetter(choice)),
      );
      await tester.tap(
        find.widgetWithText(AppButton, capitalizeFirstLetter(choice)),
      );
      await pumpFrames(tester);

      final int openQuestions = dependencies.personStepRepository
          .listOpenPersonSteps()
          .length;
      expect(openQuestions, 0);
      expect(find.text(questionText), findsNothing);
    }
  });

  testWidgets('test_run_window_screen_property_stop_ends_the_run_here', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = removeApprovals(
      buildGalleryDependencies(),
    );
    final AppNavigation navigation = await _pumpReleaseWindow(
      tester,
      dependencies,
    );

    await tester.tap(find.byTooltip(stopAgentLabel));
    await pumpFrames(tester);

    final Run cancelled = dependencies.taskRepository.findRun(
      GalleryRunIds.release42,
    );
    expect(isRunActive(cancelled), isFalse);
    expect(navigation.routes, const <AppRoute>[_releaseRunRoute]);
    expect(find.byTooltip(stopAgentLabel), findsNothing);
  });

  testWidgets('test_run_window_screen_property_retry_reopens_the_same_run', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = removeApprovals(
      buildGalleryDependencies(),
    );
    final AppNavigation navigation = await pumpRunWindow(
      tester,
      runId: galleryFailedRun.id,
      dependencies: dependencies,
      onTopSwitch: RecordingOnTopSwitch(),
    );

    await tester.tap(find.textContaining('Retry'));
    await pumpFrames(tester);

    expect(navigation.currentRoute, TaskRunRoute(galleryFailedRun.id));
    final Run retried = dependencies.taskRepository.findRun(
      galleryFailedRun.id,
    );
    expect(retried.number, galleryFailedRun.number);
    expect(isRunActive(retried), isTrue);
    expect(find.text(retryRunLabel), findsNothing);
  });
}

ApprovalRequest _askToPush(RunId runId, int round) {
  return ApprovalRequest(
    id: ApprovalId('approval-${runId.value}-$round'),
    runId: runId,
    action: PushCommitsAction(
      repository: 'github.com/acme/app',
      branch: 'release',
      commits: <String>['a41f2c0 Round $round'],
    ),
    requestedBy: GalleryDeviceIds.macStudio,
    requestedAt: galleryNow,
    decision: null,
  );
}
