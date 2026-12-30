import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/agent_node_box.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_preview.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_agent_catalog.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_workflows.dart';
import '../../../support/widget_harness.dart';
import 'support/random_diagram_layouts.dart';
import 'support/step_box_finder.dart';

const double _connector = 24;
const double _tolerance = 0.01;
const double _largestRowDistance = 400;

List<WorkflowAgent> _randomStraightSteps(Random random) {
  final double column = randomCanvasPosition(random).horizontal;
  final double rowDistance = 1 + random.nextDouble() * _largestRowDistance;
  final List<WorkflowAgent> steps = randomAgents(random);
  return <WorkflowAgent>[
    for (int index = 0; index < steps.length; index += 1)
      steps[index].copyWith(
        position: CanvasPosition(
          horizontal: column,
          vertical: index * rowDistance,
        ),
      ),
  ];
}

int _countColumns(List<WorkflowAgent> steps) {
  final Set<double> columns = <double>{
    for (final WorkflowAgent step in steps) step.position.horizontal,
  };
  return columns.length;
}

Future<void> _pumpPreview(
  WidgetTester tester,
  Random random, {
  required List<WorkflowAgent> steps,
}) {
  return pumpScrollableAtWidth(
    tester,
    width: randomWidth(random, least: narrowestWidth, most: widestWidth),
    child: WorkflowPreview(
      steps: steps,
      connections: const <AgentConnection>[],
      deviceNames: DeviceNames(galleryDevices),
      catalog: galleryAgentCatalog,
    ),
  );
}

void main() {
  testWidgets('test_workflow_preview_property_straight_steps_stand_one_'
      'connector_apart', (WidgetTester tester) async {
    final Random random = seededRandom(119401);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final List<WorkflowAgent> steps = _randomStraightSteps(random);
      if (steps.isEmpty) {
        continue;
      }
      final List<WorkflowAgent> shuffled = List<WorkflowAgent>.of(steps);
      shuffled.shuffle(random);
      await _pumpPreview(tester, random, steps: shuffled);

      for (int j = 1; j < steps.length; j += 1) {
        final Rect earlier = tester.getRect(findStepBox(steps[j - 1].id));
        final Rect later = tester.getRect(findStepBox(steps[j].id));
        final double stepHeight = tester
            .getSize(findStepBox(steps[j].id))
            .height;
        expect(later.left, closeTo(earlier.left, _tolerance));
        expect(
          (later.top - earlier.bottom) / earlier.height,
          closeTo(_connector / stepHeight, _tolerance),
        );
      }
    }
  });

  testWidgets('test_workflow_preview_property_branching_steps_keep_their_'
      'rows', (WidgetTester tester) async {
    final Random random = seededRandom(119402);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final List<WorkflowAgent> steps = randomLaidOutWorkflow(random).agents;
      if (_countColumns(steps) < 2) {
        continue;
      }
      await _pumpPreview(tester, random, steps: steps);

      for (final WorkflowAgent step in steps) {
        final AgentNodeBox box = tester.widget(findStepBox(step.id));
        expect(box.node.position.vertical, step.position.vertical);
      }
    }
  });
}
