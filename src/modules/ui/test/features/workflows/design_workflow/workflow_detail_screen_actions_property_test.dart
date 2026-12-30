import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/workflow_quick_start.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/held_save_repositories.dart';
import 'random_workflow_records.dart';
import 'support/moving_on_while_held.dart';
import 'workflow_detail_scene.dart';

const Duration _betweenTwoTaps = Duration(milliseconds: 80);

typedef _HeldStartPage = ({
  DetailPage page,
  SaveHold taskHold,
  Completer<void> hold,
});

Future<_HeldStartPage> _openHeldStartPage(
  WidgetTester tester,
  Random random,
) async {
  final SaveHold taskHold = SaveHold();
  final DetailPage page = await openDetailPage(
    tester,
    random: random,
    workflow: randomSignableWorkflow(random),
    change: null,
    projects: oneDetailProject,
    taskHold: taskHold,
    taskRefusal: null,
  );
  final Completer<void> hold = Completer<void>();
  taskHold.hold = hold;
  return (page: page, taskHold: taskHold, hold: hold);
}

void main() {
  testWidgets('test_workflow_detail_screen_start_now_property_double_taps_'
      'start_one_task', (WidgetTester tester) async {
    final Random random = seededRandom(1220504);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _HeldStartPage held = await _openHeldStartPage(tester, random);
      final DetailPage page = held.page;

      final Finder startNow = find.widgetWithText(AppButton, startNowLabel);
      await tester.ensureVisible(startNow);
      await tester.tap(startNow);
      if (random.nextBool()) {
        await tester.pump(_betweenTwoTaps);
      }
      await tester.tap(startNow, warnIfMissed: false);
      await tester.pump(_betweenTwoTaps);
      held.hold.complete();
      await pumpFrames(tester);

      expect(tester.takeException(), isNull);
      expect(held.taskHold.saveCount, 1);
      expect(page.tasks.listTasks().length, 1);
      expect(page.navigation.currentRoute, isA<TaskRunRoute>());
    }
  });

  testWidgets('test_workflow_detail_screen_start_now_property_a_person_who_'
      'moved_on_stays_where_they_went', (WidgetTester tester) async {
    final Random random = seededRandom(1220505);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _HeldStartPage held = await _openHeldStartPage(tester, random);
      final DetailPage page = held.page;

      await tapDetailButton(tester, startNowLabel);
      await checkMovingOnOutlastsHeldSave(
        tester,
        random: random,
        navigation: page.navigation,
        hold: held.hold,
      );

      expect(page.tasks.listTasks().length, 1);
    }
  });

  testWidgets('test_workflow_detail_screen_build_page_property_deleted_'
      'elsewhere_closes_the_page', (WidgetTester tester) async {
    final Random random = seededRandom(1220507);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await openRandomDetailPage(tester, random);

      await page.workflows.deleteWorkflow(page.workflow.id);
      await pumpFrames(tester);

      expect(tester.takeException(), isNull);
      expect(
        page.navigation.routes,
        isNot(contains(WorkflowDetailRoute(page.workflow.id))),
      );
    }
  });
}
