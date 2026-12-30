import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/agent_node_box.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_detail_screen.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_preview.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_step_panel.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/workflow_graph.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import 'random_workflow_records.dart';
import 'workflow_detail_scene.dart';

String _readSummary(WidgetTester tester) {
  final PageHeader header = tester.widget<PageHeader>(find.byType(PageHeader));
  return joinSegmentTexts(header.summary);
}

void main() {
  test('test_workflow_detail_screen_constructor_property_keeps_every_'
      'field', () {
    final Random random = seededRandom(1220401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final Workflow workflow = randomStoredWorkflow(random, index: i);
      final AppNavigation navigation = AppNavigation(
        initialRoute: WorkflowDetailRoute(workflow.id),
      );
      final WorkflowDetailScreen screen = buildDetailScreen(
        workflowId: workflow.id,
        dependencies: dependencies,
        navigation: navigation,
      );

      expect(screen.workflowId, workflow.id);
      expect(screen.dependencies, same(dependencies));
      expect(screen.navigation, same(navigation));
    }
  });

  testWidgets('test_workflow_detail_screen_constructor_property_shows_the_'
      'given_workflow', (WidgetTester tester) async {
    final Random random = seededRandom(1220402);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await openRandomDetailPage(tester, random);

      expect(find.text(page.workflow.name), findsWidgets);
      expect(
        page.navigation.currentRoute,
        WorkflowDetailRoute(page.workflow.id),
      );
    }
  });

  testWidgets('test_workflow_detail_screen_build_page_property_never_'
      'overflows', (WidgetTester tester) async {
    final Random random = seededRandom(1220404);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await openRandomDetailPage(tester, random);

      expect(tester.takeException(), isNull, reason: page.workflow.name);
    }
  });

  testWidgets('test_workflow_detail_screen_build_page_property_summary_reads_'
      'availability_and_signature', (WidgetTester tester) async {
    final Random random = seededRandom(1220405);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await openRandomDetailPage(tester, random);
      final String summary = _readSummary(tester);
      final WorkspaceScope availability = page.workflow.availability;
      final WorkflowSignature? signature = page.workflow.signature;

      expect(summary, startsWith('In '));
      if (availability is AllWorkspaces) {
        expect(summary, contains('all workspaces'));
      } else {
        expect(summary, contains('acme'));
      }
      if (signature == null) {
        expect(summary, endsWith(' · not signed yet'));
        continue;
      }
      final String signedOn =
          'signed on ${describeExpectedSigner(signature.signedBy)}';
      final DateTime? signedAt = signature.signedAt;
      if (signedAt == null) {
        expect(summary, endsWith(' · $signedOn'));
      } else {
        final int minutes = detailNow.difference(signedAt).inMinutes;
        expect(summary, endsWith(' · $signedOn $minutes min ago'));
      }
    }
  });

  testWidgets('test_workflow_detail_screen_build_page_property_source_is_the_'
      'signed_document_line_for_line', (WidgetTester tester) async {
    final Random random = seededRandom(1220406);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await openRandomDetailPage(tester, random);
      final WorkflowSignature? signature = page.workflow.signature;

      if (signature == null) {
        expect(find.text(showSourceLabel), findsNothing);
        expect(find.byType(CodeBlock), findsNothing);
        continue;
      }
      final List<String> expected = signature.signedDocument.split('\n');
      if (expected.last.isEmpty) {
        expected.removeLast();
      }
      await tester.ensureVisible(find.text(showSourceLabel));
      await tester.tap(find.text(showSourceLabel));
      await tester.pump();
      final CodeBlock block = tester.widget<CodeBlock>(find.byType(CodeBlock));
      expect(<String>[
        for (final CodeBlockLine line in block.lines) line.text,
      ], expected);
    }
  });

  testWidgets('test_workflow_detail_screen_build_steps_property_every_step_'
      'is_on_the_map_once', (WidgetTester tester) async {
    final Random random = seededRandom(1220407);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await openRandomDetailPage(tester, random);
      final List<WorkflowAgentId> shownStepIds = <WorkflowAgentId>[
        for (final AgentNodeBox box in tester.widgetList<AgentNodeBox>(
          find.byType(AgentNodeBox),
        ))
          box.node.stepId,
      ];

      expect(shownStepIds.toSet().length, shownStepIds.length);
      expect(shownStepIds.toSet(), <WorkflowAgentId>{
        for (final WorkflowAgent agent in page.workflow.agents) agent.id,
      });
    }
  });

  testWidgets('test_workflow_detail_screen_build_steps_property_the_panel_'
      'follows_the_chosen_step', (WidgetTester tester) async {
    final Random random = seededRandom(1220408);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await openRandomDetailPage(tester, random);
      if (page.workflow.agents.isEmpty) {
        continue;
      }
      expect(
        tester
            .widget<WorkflowStepPanel>(find.byType(WorkflowStepPanel))
            .step
            .id,
        orderAgents(page.workflow).first.id,
      );
      final WorkflowAgent chosen = pickOne(random, page.workflow.agents);

      tester
          .widget<WorkflowPreview>(find.byType(WorkflowPreview))
          .onStepPressed!(chosen.id);
      await tester.pump();

      final WorkflowStepPanel panel = tester.widget(
        find.byType(WorkflowStepPanel),
      );
      expect(panel.step, chosen);
    }
  });
}
