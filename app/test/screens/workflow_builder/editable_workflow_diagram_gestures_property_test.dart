import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';

import '../../support/random_inputs.dart';
import 'support/editable_diagram_scene.dart';
import 'support/opened_diagram_targets.dart';

const double _tolerance = 1e-6;

void main() {
  testWidgets('test_continue_drag_property_moved_step_follows_the_'
      'pointer', (WidgetTester tester) async {
    final Random random = seededRandom(1191307);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramAtAgent? target = await openDiagramAtReachableStep(
        tester,
        random,
      );
      if (target == null) {
        continue;
      }
      final double scale = readCanvasScale(tester);
      final Offset shift = randomDragShift(random);

      await dragThrough(tester, target.agent.global, <Offset>[
        target.agent.global + shift,
      ]);

      final CanvasPosition expected = moveCanvasPosition(
        target.agent.agent.position,
        shift / scale,
      );
      final CanvasPosition moved = target.open.scene.moves.single.position;
      expect(moved.horizontal, closeTo(expected.horizontal, _tolerance));
      expect(moved.vertical, closeTo(expected.vertical, _tolerance));
    }
  });

  testWidgets('test_continue_drag_property_moved_step_never_leaves_the_'
      'canvas_origin', (WidgetTester tester) async {
    final Random random = seededRandom(1191308);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramAtAgent? target = await openDiagramAtReachableStep(
        tester,
        random,
      );
      if (target == null) {
        continue;
      }
      final Offset grabbedPoint = target.agent.global;
      final Offset farUpLeft = grabbedPoint - const Offset(3000, 3000);

      await dragThrough(tester, grabbedPoint, <Offset>[
        grabbedPoint + randomDragShift(random),
        farUpLeft,
      ]);

      final CanvasPosition moved = target.open.scene.moves.single.position;
      expect(moved.horizontal, 0);
      expect(moved.vertical, 0);
    }
  });

  testWidgets('test_continue_drag_property_drawing_tracks_every_move', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1191309);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramAtAgent? target = await openDiagramAtReachableAgent(
        tester,
        random,
        findPoint: findOutputPortOf,
      );
      if (target == null) {
        continue;
      }
      final ReachableAgent start = target.agent;
      final TestGesture gesture = await tester.startGesture(start.global);
      Offset pointer = start.global;

      for (int step = 0; step < 3; step += 1) {
        pointer = pointer + randomDragShift(random);
        await gesture.moveTo(pointer);
        await tester.pump();
        final EdgeCurve drawn = readShownDiagram(tester).drawnEdge!;
        final Offset expected = findCanvasPointAt(tester, pointer);
        expect((drawn.end - expected).distance, lessThan(_tolerance));
      }
      await gesture.up();
      await tester.pump();
    }
  });

  testWidgets('test_finish_drag_property_output_dropped_on_a_step_'
      'connects_into_it', (WidgetTester tester) async {
    final Random random = seededRandom(1191310);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await expectOutputDropConnectsIntoStep(tester, random);
    }
  });

  testWidgets('test_finish_drag_property_input_dropped_on_a_step_'
      'connects_from_it', (WidgetTester tester) async {
    final Random random = seededRandom(1191311);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await expectInputDropConnectsFromStep(tester, random);
    }
  });

  testWidgets('test_finish_drag_property_dropped_on_nothing_connects_'
      'nothing', (WidgetTester tester) async {
    final Random random = seededRandom(1191312);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FindAgentPoint findStartPort = random.nextBool()
          ? findOutputPortOf
          : findInputPortOf;
      final DiagramAtAgentAndEmptyPoint? target =
          await openDiagramAtAgentAndEmptyPoint(
            tester,
            random,
            findPoint: findStartPort,
          );
      if (target == null) {
        continue;
      }

      await dragThrough(tester, target.agent.global, <Offset>[target.empty]);

      expect(target.open.scene.reportCount, 0);
      expect(readShownDiagram(tester).drawnEdge, isNull);
    }
  });
}
