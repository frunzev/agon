import 'dart:math';

import 'package:agent_orchestration/features/workflows/sign_workflow/change_settlement.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/refused_action_properties.dart';
import '../design_workflow/random_workflow_records.dart';
import '../design_workflow/unsigned_settlement_repository.dart';
import '../design_workflow/workflow_change_scene.dart';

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
  final AppNavigation navigation = await openChangeRoute(
    tester,
    random: random,
    workflow: workflow,
    shown: shown,
  );
  return (
    workflow: workflow,
    stored: stored,
    shown: shown,
    navigation: navigation,
  );
}

Future<void> _settleThenCloseNotice(WidgetTester tester, Random random) async {
  await tapChangeAction(tester, pickOne(random, _actions));
  await pumpFrames(tester);
  await tapButtonLabelled(tester, refusalCloseLabel);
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

      await _settleThenCloseNotice(tester, random);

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
      await _settleThenCloseNotice(tester, random);

      await tapChangeAction(tester, pickOne(random, _actions));
      await pumpFrames(tester);

      expect(page.shown.settlementAttempts, 2);
      expect(page.stored.findPendingChange(page.workflow.id), isNull);
      expect(find.text(stillUnsignedExplanation), findsNothing);
      expect(page.navigation.routes, const <AppRoute>[changeWorkflowsRoute]);
    }
  });
}
