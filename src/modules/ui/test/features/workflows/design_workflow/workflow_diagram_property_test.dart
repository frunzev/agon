import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/agent_node_box.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_diagram.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/widgets/clickable.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import 'support/random_diagram_layouts.dart';
import 'support/step_box_finder.dart';

const Size _wholeDiagram = Size(4600, 1400);

Future<void> _pumpDiagram(
  WidgetTester tester, {
  required Workflow workflow,
  required ValueChanged<WorkflowAgentId>? onStepPressed,
}) async {
  useViewSize(tester, _wholeDiagram);
  await tester.pumpWidget(
    wrapInApp(
      WorkflowDiagram(
        size: _wholeDiagram,
        nodes: describeSavedNodes(workflow),
        edges: describeSavedEdges(workflow),
        onStepPressed: onStepPressed,
      ),
      platform: desktopPlatform,
    ),
  );
}

void main() {
  testWidgets('test_workflow_diagram_property_a_tap_names_the_pressed_step', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1192201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Workflow workflow = randomLaidOutWorkflow(random);
      final List<WorkflowAgentId> pressedSteps = <WorkflowAgentId>[];
      await _pumpDiagram(
        tester,
        workflow: workflow,
        onStepPressed: pressedSteps.add,
      );

      for (final WorkflowAgent agent in workflow.agents) {
        await tester.tap(findStepBox(agent.id));
      }

      expect(pressedSteps, <WorkflowAgentId>[
        for (final WorkflowAgent agent in workflow.agents) agent.id,
      ]);
    }
  });

  testWidgets('test_workflow_diagram_property_without_a_press_nothing_taps', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1192202);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Workflow workflow = randomLaidOutWorkflow(random);
      await _pumpDiagram(tester, workflow: workflow, onStepPressed: null);

      expect(find.byType(AgentNodeBox), findsNWidgets(workflow.agents.length));
      expect(find.byType(Clickable), findsNothing);
    }
  });
}
