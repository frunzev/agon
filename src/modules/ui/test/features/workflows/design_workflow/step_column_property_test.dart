import 'dart:math';
import 'dart:ui';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/step_column.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_workflows.dart';
import 'support/random_diagram_layouts.dart';

const double _connector = 24;

List<WorkflowAgentId> _listIds(List<WorkflowAgent> steps) {
  return <WorkflowAgentId>[for (final WorkflowAgent step in steps) step.id];
}

List<(double, double)> _listPlaces(List<WorkflowAgent> steps) {
  return <(double, double)>[
    for (final WorkflowAgent step in steps)
      (step.position.horizontal, step.position.vertical),
  ];
}

List<WorkflowAgent> _randomStraightSteps(Random random) {
  final double column = randomCanvasPosition(random).horizontal;
  return <WorkflowAgent>[
    for (final WorkflowAgent step in randomAgents(random))
      step.copyWith(
        position: CanvasPosition(
          horizontal: column,
          vertical: randomCanvasPosition(random).vertical,
        ),
      ),
  ];
}

void _expectOneColumn(List<WorkflowAgent> steps) {
  for (int i = 1; i < steps.length; i += 1) {
    final Rect earlier = findNodeRect(
      steps[i - 1].position,
      nodeHeight: CanvasMetrics.nodeHeight,
    );
    final Rect later = findNodeRect(
      steps[i].position,
      nodeHeight: CanvasMetrics.nodeHeight,
    );
    expect(later.left, earlier.left);
    expect(later.top - earlier.bottom, _connector);
  }
}

void main() {
  test('test_place_steps_in_column_property_keeps_the_order', () {
    final Random random = seededRandom(119501);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<WorkflowAgent> steps = randomAgents(random);
      final List<WorkflowAgent> column = placeStepsInColumn(
        steps,
        nodeHeight: CanvasMetrics.nodeHeight,
      );

      expect(_listIds(column), _listIds(steps));
      _expectOneColumn(column);
    }
  });

  test('test_arrange_steps_property_a_straight_workflow_reads_downwards', () {
    final Random random = seededRandom(119502);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<WorkflowAgent> steps = _randomStraightSteps(random);
      final List<WorkflowAgent> arranged = arrangeSteps(
        steps,
        nodeHeight: CanvasMetrics.nodeHeight,
      );

      expect(_listIds(arranged), unorderedEquals(_listIds(steps)));
      _expectOneColumn(arranged);
      double heightAbove = double.negativeInfinity;
      for (final WorkflowAgentId stepId in _listIds(arranged)) {
        final WorkflowAgent drawn = steps.singleWhere(
          (WorkflowAgent step) => step.id == stepId,
        );
        expect(drawn.position.vertical, greaterThanOrEqualTo(heightAbove));
        heightAbove = drawn.position.vertical;
      }
    }
  });

  test('test_arrange_steps_property_several_columns_are_only_spread', () {
    final Random random = seededRandom(119503);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<WorkflowAgent> steps = randomLaidOutWorkflow(random).agents;
      final Set<double> columns = <double>{
        for (final WorkflowAgent step in steps) step.position.horizontal,
      };
      if (columns.length < 2) {
        continue;
      }
      final List<WorkflowAgent> arranged = arrangeSteps(
        steps,
        nodeHeight: CanvasMetrics.nodeHeight,
      );

      expect(_listIds(arranged), _listIds(steps));
      expect(_listPlaces(arranged), _listPlaces(spreadWideSteps(steps)));
    }
  });
}
