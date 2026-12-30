import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/screens/held_save_repositories.dart';
import '../../../support/screens/planned_refusal.dart';
import '../../../support/screens/random_width_routes.dart';
import '../../../support/screens/refusing_library_action_repositories.dart';
import 'held_workflow_repository.dart';
import 'random_workflow_records.dart';

const String discardChangeLabel = 'Discard change';
const String signChangeLabel = 'Sign change';
const SectionRoute changeWorkflowsRoute = SectionRoute(AppSection.workflows);

typedef SettlePage = ({
  Workflow workflow,
  FakeWorkflowRepository stored,
  SaveHold saveHold,
  AppNavigation navigation,
});

typedef HeldSettlePage = ({SettlePage page, Completer<void> hold});

Future<AppNavigation> openChangeRoute(
  WidgetTester tester, {
  required Random random,
  required Workflow workflow,
  required WorkflowRepository shown,
}) {
  return openRouteAtRandomWidth(
    tester,
    random: random,
    sectionRoute: changeWorkflowsRoute,
    openedRoute: WorkflowChangeRoute(workflow.id),
    dependencies: replaceRepositories(
      buildGalleryDependencies(),
      workflowRepository: shown,
    ),
  );
}

Future<SettlePage> openSettlePage(
  WidgetTester tester,
  Random random, {
  required PlannedRefusal? refusal,
}) async {
  final Workflow workflow = randomSignableWorkflow(random);
  final FakeWorkflowRepository stored = buildRecordRepository(
    workflows: <Workflow>[workflow],
    changes: <WorkflowChange>[randomChangeOf(random, workflow)],
  );
  final SaveHold saveHold = SaveHold();
  final WorkflowRepository shown = refusal == null
      ? HeldWorkflowRepository(stored: stored, saveHold: saveHold)
      : RefusingWorkflowRepository(stored: stored, refusal: refusal);
  final AppNavigation navigation = await openChangeRoute(
    tester,
    random: random,
    workflow: workflow,
    shown: shown,
  );
  return (
    workflow: workflow,
    stored: stored,
    saveHold: saveHold,
    navigation: navigation,
  );
}

Future<HeldSettlePage> openHeldSettlePage(
  WidgetTester tester,
  Random random,
) async {
  final SettlePage page = await openSettlePage(tester, random, refusal: null);
  final Completer<void> hold = Completer<void>();
  page.saveHold.hold = hold;
  return (page: page, hold: hold);
}

Future<void> tapChangeAction(WidgetTester tester, String label) async {
  final Finder button = find.widgetWithText(AppButton, label);
  await tester.ensureVisible(button);
  await tester.tap(button, warnIfMissed: false);
}

bool isChangeActionEnabled(WidgetTester tester, String label) {
  final AppButton button = tester.widget<AppButton>(
    find.widgetWithText(AppButton, label),
  );
  return button.onPressed != null;
}

typedef RandomChangePage = ({
  Workflow workflow,
  WorkflowChange? change,
  FakeWorkflowRepository workflows,
  AppNavigation navigation,
});

Future<RandomChangePage> openRandomChangePage(
  WidgetTester tester,
  Random random,
) async {
  final Workflow workflow = randomStoredWorkflow(random, index: 0);
  final WorkflowChange? change = random.nextInt(4) == 0
      ? null
      : randomChangeOf(random, workflow);
  final FakeWorkflowRepository workflows = buildRecordRepository(
    workflows: <Workflow>[workflow],
    changes: <WorkflowChange>[?change],
  );
  final AppNavigation navigation = await openChangeRoute(
    tester,
    random: random,
    workflow: workflow,
    shown: workflows,
  );
  return (
    workflow: workflow,
    change: change,
    workflows: workflows,
    navigation: navigation,
  );
}
