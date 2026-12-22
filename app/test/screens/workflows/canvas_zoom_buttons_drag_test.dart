import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';

import '../../support/builder_connection_drags.dart';
import '../../support/builder_harness.dart';
import 'canvas_zoom_scene.dart';

final class _ButtonZoom {
  const _ButtonZoom({required this.label, required this.clicks});

  final String label;
  final int clicks;

  double get expectedScale {
    final double direction = label == zoomInLabel ? 1 : -1;
    return 1 + direction * clicks * CanvasZoom.buttonStep;
  }
}

const List<_ButtonZoom> _buttonZooms = <_ButtonZoom>[
  _ButtonZoom(label: zoomOutLabel, clicks: 2),
  _ButtonZoom(label: zoomInLabel, clicks: 2),
];

Future<void> _zoomWithButtons(
  WidgetTester tester,
  _ButtonZoom zoom, {
  required String keptInView,
}) async {
  await clickZoomButton(tester, zoom.label, clicks: zoom.clicks);
  final Offset nodeCentre = tester.getCenter(findDiagramNode(keptInView));
  final Offset canvasCentre = tester.getCenter(find.byType(CanvasFrame));
  await scrollWheelAt(
    tester,
    location: canvasCentre,
    scrollDelta: nodeCentre - canvasCentre,
  );
}

void main() {
  for (final _ButtonZoom zoom in _buttonZooms) {
    testWidgets(
      'a box drag at ${zoom.expectedScale}x moves it on the canvas',
      (WidgetTester tester) async {
        final AppDependencies dependencies = await openZoomBuilder(
          tester,
          tallDesktopSize,
        );
        await _zoomWithButtons(tester, zoom, keptInView: movedStepName);
        expect(
          readCanvasScale(tester),
          closeTo(zoom.expectedScale, scaleTolerance),
        );
        final CanvasPosition start = findAgentNamed(
          readPipeline(dependencies),
          movedStepName,
        ).position;
        final Offset centre = tester.getCenter(findDiagramNode(movedStepName));

        await dragBetween(tester, start: centre, end: centre + screenDrag);

        final CanvasPosition moved = findAgentNamed(
          readPipeline(dependencies),
          movedStepName,
        ).position;
        final Offset canvasDrag = screenDrag / zoom.expectedScale;
        expect(
          moved.horizontal,
          closeTo(start.horizontal + canvasDrag.dx, pixelTolerance),
        );
        expect(
          moved.vertical,
          closeTo(start.vertical + canvasDrag.dy, pixelTolerance),
        );
      },
    );

    testWidgets('drawing a connection works at ${zoom.expectedScale}x', (
      WidgetTester tester,
    ) async {
      final AppDependencies dependencies = await openZoomBuilder(
        tester,
        tallDesktopSize,
      );
      await _zoomWithButtons(tester, zoom, keptInView: 'backend');

      await expectDragConnectsAgents(
        tester,
        dependencies,
        fromName: 'backend',
        toName: 'ios',
      );
    });
  }
}
