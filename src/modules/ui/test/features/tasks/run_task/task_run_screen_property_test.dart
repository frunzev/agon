import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/conversation_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:agent_orchestration/features/tasks/run_task/shown_step.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_choices.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_run_screen.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/message_box_menus.dart';
import '../../../support/random_inputs.dart';
import '../../../support/watch_tracking_task_repository.dart';
import 'support/opened_random_run_pages.dart';
import 'support/run_page_retry_harness.dart';
import 'support/task_run_screen_scenes.dart';

void main() {
  testWidgets('test_task_run_screen_build_property_random_runs_render_whole', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(115604);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunPageScene scene = await openRandomRunPage(tester, random);

      final ConversationView chat = tester.widget(
        find.byType(ConversationView),
      );
      expect(tester.takeException(), isNull);
      expect(find.byType(TaskRunScreen), findsOneWidget);
      final RunStep stepWithWork = findStepWithWork(
        run: scene.run,
        shownStep: chooseDefaultShownStep(scene.run),
      );
      expect(chat.step.name, stepWithWork.name);
    }
  });

  testWidgets('test_task_run_screen_property_every_step_can_be_read', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(115606);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunPageScene scene = await openRandomRunPage(tester, random);
      final RunStep step = pickOne(random, scene.run.steps);
      await openBoxMenu(
        tester,
        box: find.byType(RunMessageBox),
        menuLabel: stepMenuLabel,
      );
      expect(listMenuOptions(tester), <String>[
        for (final RunStep shown in scene.run.steps) shown.name,
        for (final AgentSubscription other in listOtherAgents(
          task: scene.task,
          step: chooseDefaultShownStep(scene.run),
          catalog: scene.dependencies.agentCatalogRepository.catalog,
          runners: scene.dependencies.runnerRepository.listRunners(),
        ))
          other.label,
        productName,
      ]);
      await tester.tap(findMenuOption(step.name));
      await pumpFrames(tester);

      final ConversationView chat = tester.widget(
        find.byType(ConversationView),
      );
      final RunStep stepWithWork = findStepWithWork(
        run: scene.run,
        shownStep: step,
      );
      expect(chat.step.name, stepWithWork.name);
    }
  });

  testWidgets('test_task_run_screen_build_property_watches_only_while_open', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(115605);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunPageScene scene = randomRunPageScene(random);
      final WatchTrackingTaskRepository tasks = WatchTrackingTaskRepository(
        stored: scene.tasks,
      );
      final AppNavigation navigation = await openRunPage(
        tester,
        random: random,
        dependencies: replaceRepositories(
          scene.dependencies,
          taskRepository: tasks,
        ),
        runId: scene.run.id,
      );
      expect(tasks.isWatchingRun(scene.run.id), isTrue);

      navigation.openSection(const SectionRoute(AppSection.tasks));
      await pumpFrames(tester);

      expect(find.byType(TaskRunScreen), findsNothing);
      expect(tasks.isWatchingRun(scene.run.id), isFalse);
    }
  });
}
