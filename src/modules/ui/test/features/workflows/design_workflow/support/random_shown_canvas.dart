import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/canvas_view.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_bounds.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/zoomable_canvas.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_branching_workflows.dart';
import '../../../../support/random_inputs.dart';
import '../../../../support/widget_harness.dart';

const Size _screenSize = Size(widestWidth, widestWidth);
const CanvasView startingCanvasView = CanvasView(
  scale: 1,
  offset: Offset(AppSpacing.space5, AppSpacing.space5),
);
const double _smallestViewportSide = 240;
const double _largestViewportSide = 1200;

final class ShownCanvas {
  const ShownCanvas({
    required this.movedView,
    required this.viewport,
    required this.diagramBounds,
    required this.positions,
  });

  final ValueNotifier<CanvasView?> movedView;
  final Size viewport;
  final Rect diagramBounds;
  final List<CanvasPosition> positions;

  CanvasView get view {
    return movedView.value ??
        fitCanvasView(diagramBounds: diagramBounds, viewport: viewport);
  }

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
      nodeHeight: CanvasMetrics.nodeHeight,
    ),
    nodeHeight: CanvasMetrics.nodeHeight,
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
  final ValueNotifier<CanvasView?> movedView = ValueNotifier<CanvasView?>(
    startingCanvasView,
  );
  addTearDown(movedView.dispose);

  useViewSize(tester, _screenSize);
  await tester.pumpWidget(
    wrapInApp(
      Center(
        child: SizedBox.fromSize(
          size: viewport,
          child: ZoomableCanvas(
            movedView: movedView,
            diagramBounds: diagramBounds,
            child: SizedBox.fromSize(size: measureCanvas(diagramBounds)),
          ),
        ),
      ),
      platform: desktopPlatform,
    ),
  );
  return ShownCanvas(
    movedView: movedView,
    viewport: viewport,
    diagramBounds: diagramBounds,
    positions: positions,
  );
}
