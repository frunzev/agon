import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';

import '../../support/random_inputs.dart';
import 'support/editable_diagram_scene.dart';
import 'support/opened_diagram_targets.dart';
import 'support/random_diagram_layouts.dart';

void main() {
  testWidgets('test_select_at_property_tapping_a_step_selects_it', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1191301);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramAtAgent? target = await openDiagramAtReachableStep(
        tester,
        random,
      );
      if (target == null) {
        continue;
      }

      await tester.tapAt(target.agent.global);
      await tester.pump();

      expect(target.open.scene.selectedAgents, <Object>[
        target.agent.agent.id,
      ]);
      expect(target.open.scene.reportCount, 1);
    }
  });

  testWidgets('test_select_at_property_tapping_empty_canvas_clears', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1191302);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramAtEmptyPoint? target = await openDiagramAtEmptyPoint(
        tester,
        random,
      );
      if (target == null) {
        continue;
      }

      await tester.tapAt(target.empty);
      await tester.pump();

      expect(target.open.scene.clearCount, 1);
      expect(target.open.scene.reportCount, 1);
    }
  });

  testWidgets('test_select_at_property_tapping_a_label_selects_its_'
      'connection', (WidgetTester tester) async {
    final Random random = seededRandom(1191303);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenDiagram open = await openLaidOutDiagram(tester, random);
      final List<DiagramEdge> labelled = <DiagramEdge>[
        for (final DiagramEdge edge in describeSavedEdges(open.workflow))
          if (edge.label != null) edge,
      ];
      if (labelled.isEmpty) {
        continue;
      }
      final DiagramEdge edge = pickOne(random, labelled);
      final Offset centre = findLabelCentre(edge.route);
      final Offset global = findGlobalCanvasPoint(tester, centre);
      final bool isOnAStep = open.workflow.agents.any(
        (WorkflowAgent agent) =>
            findNodeRect(agent.position)
                .inflate(CanvasMetrics.portHitRadius)
                .contains(centre),
      );
      if (isOnAStep || !isReachable(tester, global)) {
        continue;
      }

      await tester.tapAt(global);
      await tester.pump();

      expect(open.scene.reportCount, 1);
      expect(open.scene.selectedConnections, hasLength(1));
    }
  });

  testWidgets('test_start_drag_property_grabbing_a_step_moves_only_it', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1191304);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramAtAgent? target = await openDiagramAtReachableStep(
        tester,
        random,
      );
      if (target == null) {
        continue;
      }

      await dragThrough(tester, target.agent.global, <Offset>[
        target.agent.global + randomDragShift(random),
      ]);

      expect(target.open.scene.moves.single.agentId, target.agent.agent.id);
      expect(target.open.scene.reportCount, 1);
    }
  });

  testWidgets('test_start_drag_property_grabbing_empty_canvas_pans_'
      'silently', (WidgetTester tester) async {
    final Random random = seededRandom(1191305);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramAtEmptyPoint? target = await openDiagramAtEmptyPoint(
        tester,
        random,
      );
      if (target == null) {
        continue;
      }
      final Offset empty = target.empty;
      final Offset originBefore = findGlobalCanvasPoint(tester, Offset.zero);
      final Offset shift = randomDragShift(random);

      await dragThrough(tester, empty, <Offset>[empty + shift]);

      final Offset originAfter = findGlobalCanvasPoint(tester, Offset.zero);
      expect((originAfter - originBefore - shift).distance, lessThan(1e-3));
      expect(target.open.scene.reportCount, 0);
    }
  });

  testWidgets('test_start_drag_property_grabbing_a_port_draws_no_move', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1191306);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await expectOutputDropConnectsIntoStep(tester, random);
    }
  });
}
