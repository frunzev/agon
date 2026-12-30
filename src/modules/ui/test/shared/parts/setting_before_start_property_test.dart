import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/tasks/start_task/task_start.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_detail_screen.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_quick_start.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../features/workflows/design_workflow/support/moving_on_while_held.dart';
import '../../support/app_harness.dart';
import '../../support/fakes.dart';
import '../../support/gallery/gallery_identifiers.dart';
import '../../support/random_inputs.dart';
import '../../support/screens/held_save_repositories.dart';
import '../../support/screens/out_of_order_saves.dart';
import '../../support/screens/quick_setting_choices.dart';
import '../../support/screens/refused_action_properties.dart';

const String _refusal = 'Nobody may change this';
const List<WorkflowId> _signedWorkflows = <WorkflowId>[
  GalleryWorkflowIds.release,
  GalleryWorkflowIds.nightlyTests,
  GalleryWorkflowIds.docsSync,
];

typedef _WaitingButton = ({
  String label,
  String functionName,
  AppRoute route,
  int Function(AppDependencies stored) countDone,
});

const List<_WaitingButton> _waitingButtons = <_WaitingButton>[
  (
    label: startTaskLabel,
    functionName: 'start_task_and_show_run',
    route: TaskDetailRoute(GalleryTaskIds.cleanUpBranches),
    countDone: _countStartedRuns,
  ),
  (
    label: signWorkflowLabel,
    functionName: 'sign_when_saved',
    route: WorkflowDetailRoute(GalleryWorkflowIds.featurePipeline),
    countDone: _countSignatures,
  ),
];

int _countStartedRuns(AppDependencies stored) {
  return stored.taskRepository.listRuns(GalleryTaskIds.cleanUpBranches).length;
}

int _countSignatures(AppDependencies stored) {
  final Workflow workflow = stored.workflowRepository.findWorkflow(
    GalleryWorkflowIds.featurePipeline,
  );
  return workflow.signature == null ? 0 : 1;
}

typedef _PressedPage = ({
  AppDependencies stored,
  OutOfOrderSaves saves,
  Map<String, String> chosen,
});

Future<_PressedPage> _chooseThenPress(
  WidgetTester tester, {
  required Random random,
  required _WaitingButton button,
}) async {
  final AppDependencies stored = buildGalleryDependencies();
  final OutOfOrderSaves saves = OutOfOrderSaves(random);
  await openSettingsPage(
    tester,
    route: button.route,
    dependencies: holdSettingSaves(stored, saves),
  );

  final Map<String, String> chosen = await chooseQuickly(tester, random);
  await tapButtonLabelled(tester, button.label);
  return (stored: stored, saves: saves, chosen: chosen);
}

bool _canStartNow(WidgetTester tester) {
  return tester
      .widgetList<AppButton>(find.widgetWithText(AppButton, startNowLabel))
      .any((AppButton button) => button.onPressed != null);
}

void main() {
  for (final _WaitingButton button in _waitingButtons) {
    testWidgets('test_${button.functionName}_property_waits_for_every_quick_'
        'choice', (WidgetTester tester) async {
      final Random random = seededRandom(1270801);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _PressedPage page = await _chooseThenPress(
          tester,
          random: random,
          button: button,
        );
        await tapButtonLabelled(tester, button.label);

        while (page.saves.waitingCount > 0) {
          expect(button.countDone(page.stored), 0);
          page.saves.releaseRandomSave();
          await pumpFrames(tester);
        }

        expect(button.countDone(page.stored), 1);
        expect(page.saves.startOrSignCount, 1);
        expect(page.saves.signedWorkflow, same(page.saves.lastSavedWorkflow));
        await openSettingsPage(
          tester,
          route: button.route,
          dependencies: page.stored,
        );
        expectShownChoices(page.chosen);
      }
    });

    testWidgets('test_${button.functionName}_property_a_refused_choice_'
        'does_nothing_and_says_so', (WidgetTester tester) async {
      final Random random = seededRandom(1270802);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _PressedPage page = await _chooseThenPress(
          tester,
          random: random,
          button: button,
        );
        if (random.nextBool()) {
          page.saves.releaseRandomSave();
          await pumpFrames(tester);
        }

        page.saves.refuseRandomSave(_refusal);
        await pumpFrames(tester);

        expect(page.saves.waitingCount, 0);
        expect(button.countDone(page.stored), 0);
        expect(find.text('${button.label} did not work'), findsOneWidget);
        expect(find.text(_refusal), findsNWidgets(2));

        await tapButtonLabelled(tester, refusalCloseLabel);
        await tapButtonLabelled(tester, refusalCloseLabel);
        await tapButtonLabelled(tester, button.label);
        expect(button.countDone(page.stored), 1);
      }
    });
  }

  testWidgets('test_start_task_and_show_run_property_a_person_who_moved_on_'
      'stays_where_they_went', (WidgetTester tester) async {
    final Random random = seededRandom(1270805);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies stored = buildGalleryDependencies();
      final SaveHold taskHold = SaveHold();
      final Completer<void> hold = Completer<void>();
      taskHold.hold = hold;
      final AppNavigation navigation = await openSettingsPage(
        tester,
        route: const TaskDetailRoute(GalleryTaskIds.cleanUpBranches),
        dependencies: replaceRepositories(
          stored,
          taskRepository: HeldTaskRepository(
            stored: stored.taskRepository,
            saveHold: taskHold,
          ),
        ),
      );
      await chooseQuickly(tester, random);
      await tapButtonLabelled(tester, startTaskLabel);

      await checkMovingOnOutlastsHeldSave(
        tester,
        random: random,
        navigation: navigation,
        hold: hold,
      );

      expect(_countStartedRuns(stored), 1);
    }
  });

  testWidgets('test_build_main_action_property_start_now_is_off_while_a_'
      'change_is_saved', (WidgetTester tester) async {
    final Random random = seededRandom(1270803);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies stored = buildGalleryDependencies();
      final OutOfOrderSaves saves = OutOfOrderSaves(random);
      final WorkflowId workflowId = pickOne(random, _signedWorkflows);
      await openSettingsPage(
        tester,
        route: WorkflowDetailRoute(workflowId),
        dependencies: holdSettingSaves(stored, saves),
      );
      expect(_canStartNow(tester), isTrue);

      await chooseQuickly(tester, random);
      while (saves.waitingCount > 0) {
        expect(_canStartNow(tester), isFalse);
        if (random.nextBool()) {
          saves.refuseRandomSave(_refusal);
        } else {
          saves.releaseRandomSave();
        }
        await pumpFrames(tester);
      }

      expect(_canStartNow(tester), isTrue);
    }
  });
}
