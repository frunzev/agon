import 'dart:math';

import 'package:agent_orchestration/features/tasks/approve_request/approval_policy_field.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_detail_screen.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_quick_start.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_step_panel.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/workflow_agent_lookup.dart';
import 'random_workflow_records.dart';
import 'workflow_detail_scene.dart';

Future<DetailPage> _openSignedPage(WidgetTester tester, Random random) {
  return openDetailPage(
    tester,
    random: random,
    workflow: randomSignableWorkflow(random),
    change: null,
    projects: oneDetailProject,
    taskHold: null,
    taskRefusal: null,
  );
}

WorkflowStepPanel _readPanel(WidgetTester tester) {
  return tester.widget(find.byType(WorkflowStepPanel));
}

Finder _findInPanel<T extends Widget>() {
  return find.descendant(
    of: find.byType(WorkflowStepPanel),
    matching: find.byType(T),
  );
}

WorkflowAgent _changeRandomSetting(Random random, WorkflowAgent step) {
  return switch (random.nextInt(3)) {
    0 => step.withChoice(
      AgentChoice(
        agent: AgentKind.geminiCli,
        model: 'model-${randomText(random)}',
      ),
    ),
    1 => step.withApprovalPolicy(switch (step.approvalPolicy) {
      ApprovalPolicy.neverAsk => ApprovalPolicy.askBeforeRiskyActions,
      _ => ApprovalPolicy.neverAsk,
    }),
    _ => step.copyWith(
      runsOn: RunnerWithLabels(<String>['label-${randomText(random)}x']),
    ),
  };
}

void main() {
  testWidgets('test_workflow_step_panel_property_a_change_waits_for_a_'
      'signature', (WidgetTester tester) async {
    final Random random = seededRandom(1220701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await _openSignedPage(tester, random);
      final WorkflowStepPanel panel = _readPanel(tester);
      final WorkflowAgent changed = _changeRandomSetting(random, panel.step);

      panel.onChanged(changed);
      await pumpFrames(tester);

      final Workflow stored = page.workflows.findWorkflow(page.workflow.id);
      expect(stored.findAgent(changed.id), changed);
      expect(page.workflows.findPendingChange(stored.id), isNotNull);
      expect(find.text(reviewChangeLabel), findsOneWidget);
      expect(find.text(startNowLabel), findsOneWidget);
      expect(_readPanel(tester).step, changed);
    }
  });

  testWidgets('test_workflow_step_panel_property_agents_have_dropdowns_and_'
      'people_have_none', (WidgetTester tester) async {
    final Random random = seededRandom(1220702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _openSignedPage(tester, random);
      final WorkflowAgent step = _readPanel(tester).step;
      final bool hasSettings =
          step.stepKind == StepKind.agent && step.choice != null;
      final Matcher expectedCount = hasSettings
          ? findsOneWidget
          : findsNothing;

      expect(_findInPanel<SelectField<AgentSubscription>>(), expectedCount);
      expect(
        _findInPanel<SelectField<String?>>(),
        hasSettings && offeredAgents.contains(step.kind)
            ? findsOneWidget
            : findsNothing,
      );
      expect(_findInPanel<SelectField<RunnerTarget>>(), expectedCount);
      expect(find.byType(ApprovalPolicySelect), expectedCount);
      expect(find.text(stepChangeHint), expectedCount);
    }
  });

  testWidgets('test_workflow_step_panel_property_each_dropdown_changes_only_'
      'its_setting', (WidgetTester tester) async {
    final Random random = seededRandom(1220703);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await _openSignedPage(tester, random);
      final WorkflowAgent step = _readPanel(tester).step;
      if (step.stepKind == StepKind.person || step.choice == null) {
        continue;
      }
      final ApprovalPolicy? policy = pickOne(random, <ApprovalPolicy?>[
        null,
        ...ApprovalPolicy.values,
      ]);

      tester
          .widget<ApprovalPolicySelect>(find.byType(ApprovalPolicySelect))
          .onChanged(policy);
      await pumpFrames(tester);

      final Workflow stored = page.workflows.findWorkflow(page.workflow.id);
      expect(stored.findAgent(step.id), step.withApprovalPolicy(policy));
    }
  });
}
