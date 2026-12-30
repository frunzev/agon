import 'dart:math';
import 'dart:ui';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges_painter.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/edge_paths.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/recorded_canvas_calls.dart';
import 'support/random_diagram_layouts.dart';

const Size _anyCanvasSize = Size(800, 600);
const double _boundsTolerance = 0.05;

final class _PaintedScene {
  const _PaintedScene({required this.edges});

  final List<DiagramEdge> edges;
}

_PaintedScene _randomScene(Random random) {
  final Workflow workflow = randomDiagramWorkflow(random);
  final List<DiagramEdge> edges = describeDiagramEdges(
    agents: workflow.agents,
    connections: workflow.connections,
    nodeHeight: CanvasMetrics.nodeHeight,
  );
  return _PaintedScene(edges: edges);
}

RecordingCanvas _paint(List<DiagramEdge> edges) {
  final RecordingCanvas canvas = RecordingCanvas();
  final DiagramEdgesPainter painter = DiagramEdgesPainter(
    edges: edges,
    color: lightAppColors.lineStrong,
  );
  painter.paint(canvas, _anyCanvasSize);
  return canvas;
}

List<RecordedPath> _listFills(RecordingCanvas canvas) {
  return <RecordedPath>[
    for (final RecordedPath path in canvas.paths)
      if (path.paint.style == PaintingStyle.fill) path,
  ];
}

Rect _findArrowedRouteBounds(EdgeRoute route) {
  final Rect lineBounds = buildEdgePath(route).getBounds();
  if (route is! LoopRoute) {
    return lineBounds.inflate(_boundsTolerance);
  }

  final Rect arrowBounds = buildArrowhead(route).getBounds();
  return lineBounds.expandToInclude(arrowBounds).inflate(_boundsTolerance);
}

void main() {
  test('test_diagram_edges_painter_paint_property_one_arrow_per_loop', () {
    final Random random = seededRandom(118701);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PaintedScene scene = _randomScene(random);

      final RecordingCanvas canvas = _paint(scene.edges);

      final int loopCount = scene.edges
          .where((DiagramEdge edge) => edge.route is LoopRoute)
          .length;
      expect(_listFills(canvas).length, loopCount);
      expect(canvas.circles, isEmpty);
      for (final RecordedPath path in canvas.paths) {
        expect(path.bounds.isFinite, isTrue);
      }
    }
  });

  test(
    'test_diagram_edges_painter_paint_property_lines_use_the_line_edge',
    () {
      final Random random = seededRandom(118702);

      for (int i = 0; i < propertyIterations; i += 1) {
        final _PaintedScene scene = _randomScene(random);

        for (final DiagramEdge edge in scene.edges) {
          final Color expected = lightAppColors.lineStrong;
          for (final RecordedPath path in _paint(<DiagramEdge>[edge]).paths) {
            expect(path.paint.color.toARGB32(), expected.toARGB32());
          }
        }
      }
    },
  );

  test('test_diagram_edges_painter_paint_property_marks_stay_on_route', () {
    final Random random = seededRandom(118703);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PaintedScene scene = _randomScene(random);

      for (final DiagramEdge edge in scene.edges) {
        final Rect allowed = _findArrowedRouteBounds(edge.route);
        for (final RecordedPath path in _paint(<DiagramEdge>[edge]).paths) {
          expect(allowed.expandToInclude(path.bounds), allowed);
        }
      }
    }
  });

  test('test_diagram_edges_painter_new_property_keeps_what_it_paints', () {
    final Random random = seededRandom(118704);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PaintedScene scene = _randomScene(random);

      final DiagramEdgesPainter painter = DiagramEdgesPainter(
        edges: scene.edges,
        color: lightAppColors.lineStrong,
      );

      expect(painter.edges, same(scene.edges));
    }
  });

  test('test_diagram_edges_painter_new_property_nothing_paints_nothing', () {
    final RecordingCanvas canvas = _paint(const <DiagramEdge>[]);

    expect(canvas.paths, isEmpty);
    expect(canvas.circles, isEmpty);
  });

  test('test_diagram_edges_painter_should_repaint_property_same_is_calm', () {
    final Random random = seededRandom(118706);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PaintedScene scene = _randomScene(random);
      final DiagramEdgesPainter painter = DiagramEdgesPainter(
        edges: scene.edges,
        color: lightAppColors.lineStrong,
      );
      final DiagramEdgesPainter twin = DiagramEdgesPainter(
        edges: scene.edges,
        color: lightAppColors.lineStrong,
      );

      expect(painter.shouldRepaint(painter), isFalse);
      expect(painter.shouldRepaint(twin), isFalse);
    }
  });

  test('test_diagram_edges_painter_should_repaint_property_new_edges', () {
    final Random random = seededRandom(118707);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PaintedScene scene = _randomScene(random);
      final DiagramEdgesPainter painter = DiagramEdgesPainter(
        edges: scene.edges,
        color: lightAppColors.lineStrong,
      );
      final DiagramEdgesPainter rebuilt = DiagramEdgesPainter(
        edges: List<DiagramEdge>.of(scene.edges),
        color: lightAppColors.lineStrong,
      );

      expect(rebuilt.shouldRepaint(painter), isTrue);
      expect(painter.shouldRepaint(rebuilt), isTrue);
    }
  });

  test('test_paint_edge_property_lines_are_as_thick_as_a_chosen_edge', () {
    final Random random = seededRandom(118709);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PaintedScene scene = _randomScene(random);
      final RecordingCanvas canvas = _paint(scene.edges);

      for (final RecordedPath path in canvas.paths) {
        if (path.paint.style == PaintingStyle.stroke) {
          expect(path.paint.strokeWidth, AppBorders.selected);
        }
      }
    }
  });

  test('test_paint_edge_property_solid_edges_draw_one_whole_line', () {
    final Random random = seededRandom(118710);

    for (int i = 0; i < propertyIterations; i += 1) {
      for (final DiagramEdge edge in _randomScene(random).edges) {
        if (edge.line != EdgeLine.solid) {
          continue;
        }
        final List<RecordedPath> paths = _paint(<DiagramEdge>[edge]).paths;
        final Rect line = buildEdgePath(edge.route).getBounds();

        expect(paths.length, 1);
        expect(paths.first.bounds, line);
      }
    }
  });

  test('test_paint_edge_property_arrowhead_covers_the_route_end', () {
    final Random random = seededRandom(118711);

    for (int i = 0; i < propertyIterations; i += 1) {
      for (final DiagramEdge edge in _randomScene(random).edges) {
        final EdgeRoute route = edge.route;
        if (route is! LoopRoute) {
          continue;
        }
        final RecordedPath arrowhead = _listFills(_paint(<DiagramEdge>[edge]))
            .single;
        final Offset end = route.corners.last;

        expect(
          arrowhead.bounds.inflate(_boundsTolerance).contains(end),
          isTrue,
        );
      }
    }
  });
}
