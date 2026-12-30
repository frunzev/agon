import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_frame.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/canvas_view.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/canvas_zoom_buttons.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

const double _wheelPixelsPerScaleFactor = 200;
const double _unchangedPinchScale = 1;
const double _readableScale = 0.75;
const double _buttonsInset = AppSpacing.space3;

const Set<PointerDeviceKind> canvasDragDevices = <PointerDeviceKind>{
  PointerDeviceKind.touch,
  PointerDeviceKind.mouse,
  PointerDeviceKind.stylus,
  PointerDeviceKind.invertedStylus,
  PointerDeviceKind.unknown,
};

class ZoomableCanvas extends StatefulWidget {
  const ZoomableCanvas({
    required this.movedView,
    required this.diagramBounds,
    required this.child,
    super.key,
  });

  final ValueNotifier<CanvasView?> movedView;
  final Rect diagramBounds;
  final Widget child;

  @override
  State<ZoomableCanvas> createState() => _ZoomableCanvasState();
}

class _ZoomableCanvasState extends State<ZoomableCanvas> {
  double _pinchScaleSoFar = _unchangedPinchScale;
  late CanvasView _fittedView;

  @override
  Widget build(BuildContext context) {
    return CanvasFrame(child: LayoutBuilder(builder: _buildViewport));
  }

  Widget _buildViewport(BuildContext context, BoxConstraints limits) {
    _fittedView = fitCanvasView(
      diagramBounds: widget.diagramBounds,
      viewport: limits.biggest,
    );
    final Offset centre = limits.biggest.center(Offset.zero);

    return ValueListenableBuilder<CanvasView?>(
      valueListenable: widget.movedView,
      builder: (BuildContext context, CanvasView? movedView, Widget? canvas) {
        final Widget placedCanvas = _buildPlacedCanvas(canvas);
        final bool isReadableAtOnce = _fittedView.scale >= _readableScale;
        if (movedView == null && isReadableAtOnce) {
          return placedCanvas;
        }

        return Stack(
          children: <Widget>[
            Positioned.fill(child: _buildMovableCanvas(placedCanvas)),
            Positioned(
              left: _buttonsInset,
              bottom: _buttonsInset,
              child: _buildZoomButtons(centre),
            ),
          ],
        );
      },
      child: OverflowBox(
        alignment: Alignment.topLeft,
        minWidth: 0,
        minHeight: 0,
        maxWidth: double.infinity,
        maxHeight: double.infinity,
        child: widget.child,
      ),
    );
  }

  Widget _buildZoomButtons(Offset centre) {
    return CanvasZoomButtons(
      onZoomOut: () => _zoomAt(centre, -CanvasZoom.buttonStep),
      onZoomIn: () => _zoomAt(centre, CanvasZoom.buttonStep),
      onFit: () => widget.movedView.value = null,
    );
  }

  CanvasView get _view => widget.movedView.value ?? _fittedView;

  Widget _buildPlacedCanvas(Widget? canvas) {
    final CanvasView view = _view;
    final Matrix4 placement = Matrix4.translationValues(
      view.offset.dx,
      view.offset.dy,
      0,
    );
    placement.scaleByDouble(view.scale, view.scale, 1, 1);

    return ClipRect(
      child: Transform(transform: placement, child: canvas),
    );
  }

  Widget _buildMovableCanvas(Widget placedCanvas) {
    return GestureDetector(
      dragStartBehavior: DragStartBehavior.down,
      supportedDevices: canvasDragDevices,
      onPanUpdate: _drag,
      child: Listener(
        behavior: HitTestBehavior.opaque,
        onPointerSignal: _receivePointerSignal,
        onPointerPanZoomStart: _startPinch,
        onPointerPanZoomUpdate: _continuePinch,
        child: placedCanvas,
      ),
    );
  }

  void _drag(DragUpdateDetails details) {
    widget.movedView.value = panCanvasView(view: _view, delta: details.delta);
  }

  void _receivePointerSignal(PointerSignalEvent event) {
    if (event is PointerScrollEvent) {
      GestureBinding.instance.pointerSignalResolver.register(
        event,
        _scrollWithWheel,
      );
    }
  }

  void _scrollWithWheel(PointerSignalEvent event) {
    final PointerScrollEvent wheel = event as PointerScrollEvent;
    _scrollAt(pointer: wheel.localPosition, scrollDelta: wheel.scrollDelta);
  }

  void _startPinch(PointerPanZoomStartEvent _) {
    _pinchScaleSoFar = _unchangedPinchScale;
  }

  void _continuePinch(PointerPanZoomUpdateEvent event) {
    final double pinchStep = event.scale / _pinchScaleSoFar;
    _pinchScaleSoFar = event.scale;

    final CanvasView view = _view;
    widget.movedView.value = zoomCanvasView(
      view: view,
      focus: event.localPosition,
      scale: view.scale * pinchStep,
    );

    _scrollAt(pointer: event.localPosition, scrollDelta: -event.panDelta);
  }

  void _scrollAt({required Offset pointer, required Offset scrollDelta}) {
    final CanvasView view = _view;
    final HardwareKeyboard keyboard = HardwareKeyboard.instance;
    final bool isZoomKeyPressed =
        keyboard.isControlPressed || keyboard.isMetaPressed;

    if (!isZoomKeyPressed) {
      widget.movedView.value = panCanvasView(view: view, delta: -scrollDelta);
      return;
    }

    final double wheelZoom = exp(-scrollDelta.dy / _wheelPixelsPerScaleFactor);
    widget.movedView.value = zoomCanvasView(
      view: view,
      focus: pointer,
      scale: view.scale * wheelZoom,
    );
  }

  void _zoomAt(Offset centre, double scaleStep) {
    final CanvasView view = _view;
    widget.movedView.value = zoomCanvasView(
      view: view,
      focus: centre,
      scale: view.scale + scaleStep,
    );
  }
}
