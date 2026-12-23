import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_branching_workflows.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const Size _screenSize = Size(widestWidth, widestWidth);
const double _smallestViewportSide = 240;
const double _largestViewportSide = 1200;

final class ShownCanvas {
  const ShownCanvas({
    required this.view,
    required this.viewport,
    required this.diagramBounds,
    required this.positions,
  });

  final ValueNotifier<CanvasView> view;
  final Size viewport;
  final Rect diagramBounds;
  final List<CanvasPosition> positions;

  Offset get middle => viewport.center(Offset.zero);
}

Future<ShownCanvas> pumpRandomCanvas(
  WidgetTester tester,
  Random random,
) async {
  final Workflow workflow = randomBranchingWorkflow(random);
  final List<CanvasPosition> positions = <CanvasPosition>[
    for (final WorkflowAgent agent in workflow.agents) agent.position,
  ];
  final Rect diagramBounds = findDiagramBounds(
    positions: positions,
    edges: describeDiagramEdges(
      agents: workflow.agents,
      connections: workflow.connections,
    ),
  );
  final Size viewport = Size(
    randomWidth(
      random,
      least: _smallestViewportSide,
      most: _largestViewportSide,
    ),
    randomWidth(
      random,
      least: _smallestViewportSide,
      most: _largestViewportSide,
    ),
  );
  final ValueNotifier<CanvasView> view = ValueNotifier<CanvasView>(
    startingCanvasView,
  );
  addTearDown(view.dispose);

  useViewSize(tester, _screenSize);
  await tester.pumpWidget(
    wrapInApp(
      Center(
        child: SizedBox.fromSize(
          size: viewport,
          child: ZoomableCanvas(
            view: view,
            diagramBounds: diagramBounds,
            child: SizedBox.fromSize(size: measureCanvas(diagramBounds)),
          ),
        ),
      ),
      platform: desktopPlatform,
    ),
  );
  return ShownCanvas(
    view: view,
    viewport: viewport,
    diagramBounds: diagramBounds,
    positions: positions,
  );
}
