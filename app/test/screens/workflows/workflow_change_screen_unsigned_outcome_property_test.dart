import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflows/change_settlement.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import '../support/refused_action_properties.dart';
import 'random_workflow_records.dart';
import 'unsigned_settlement_repository.dart';
import 'workflow_change_scene.dart';

const List<String> _actions = <String>[discardChangeLabel, signChangeLabel];

typedef UnsignedOutcomePage = ({
  Workflow workflow,
  FakeWorkflowRepository stored,
  UnsignedSettlementRepository shown,
  AppNavigation navigation,
});

Future<UnsignedOutcomePage> _openUnsignedOutcomePage(
  WidgetTester tester,
  Random random,
) async {
  final Workflow workflow = randomSignableWorkflow(random);
  final FakeWorkflowRepository stored = buildRecordRepository(
    workflows: <Workflow>[workflow],
    changes: <WorkflowChange>[randomChangeOf(random, workflow)],
  );
  final UnsignedSettlementRepository shown = UnsignedSettlementRepository(
    stored: stored,
    unsignedSettlements: 1,
  );
  await tester.pumpWidget(const SizedBox.shrink());
  final AppNavigation navigation = await pumpApp(
    tester,
    size: Size(
      randomWidth(random, least: narrowestWidth, most: widestWidth),
      desktopHeight,
    ),
    route: changeWorkflowsRoute,
    dependencies: replaceRepositories(
      buildGalleryDependencies(),
      workflowRepository: shown,
    ),
  );
  navigation.openRoute(WorkflowChangeRoute(workflow.id));
  await pumpFrames(tester);
  return (
    workflow: workflow,
    stored: stored,
    shown: shown,
    navigation: navigation,
  );
}

String _describeFailedAction(String action) => '$action did not work';

void main() {
  testWidgets('test_workflow_change_screen_settle_change_property_an_'
      'unsigned_outcome_stays_and_says_why', (WidgetTester tester) async {
    final Random random = seededRandom(1231101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final UnsignedOutcomePage page = await _openUnsignedOutcomePage(
        tester,
        random,
      );
      final String action = pickOne(random, _actions);

      await tapChangeAction(tester, action);
      await pumpFrames(tester);

      expect(find.text(_describeFailedAction(action)), findsOneWidget);
      expect(find.text(stillUnsignedExplanation), findsOneWidget);
      expect(
        page.navigation.currentRoute,
        WorkflowChangeRoute(page.workflow.id),
      );
      expect(page.shown.settlementAttempts, 1);
    }
  });

  testWidgets('test_workflow_change_screen_settle_change_property_closing_'
      'the_notice_turns_the_actions_back_on', (WidgetTester tester) async {
    final Random random = seededRandom(1231102);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final UnsignedOutcomePage page = await _openUnsignedOutcomePage(
        tester,
        random,
      );

      await tapChangeAction(tester, pickOne(random, _actions));
      await pumpFrames(tester);
      await tapButtonLabelled(tester, refusalCloseLabel);

      expect(find.text(stillUnsignedExplanation), findsNothing);
      for (final String action in _actions) {
        expect(isChangeActionEnabled(tester, action), isTrue);
      }
      expect(page.stored.findPendingChange(page.workflow.id), isNotNull);
    }
  });

  testWidgets('test_workflow_change_screen_settle_change_property_a_signed_'
      'retry_returns_to_the_list', (WidgetTester tester) async {
    final Random random = seededRandom(1231103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final UnsignedOutcomePage page = await _openUnsignedOutcomePage(
        tester,
        random,
      );
      await tapChangeAction(tester, pickOne(random, _actions));
      await pumpFrames(tester);
      await tapButtonLabelled(tester, refusalCloseLabel);

      await tapChangeAction(tester, pickOne(random, _actions));
      await pumpFrames(tester);

      expect(page.shown.settlementAttempts, 2);
      expect(page.stored.findPendingChange(page.workflow.id), isNull);
      expect(find.text(stillUnsignedExplanation), findsNothing);
      expect(page.navigation.routes, const <AppRoute>[changeWorkflowsRoute]);
    }
  });
}
