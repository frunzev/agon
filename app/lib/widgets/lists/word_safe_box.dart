import 'dart:math';

import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

/// Keeps words whole by letting them reach up to [mostExtraWidth] outside.
class WordSafeBox extends SingleChildRenderObjectWidget {
  const WordSafeBox({
    required this.mostExtraWidth,
    required Widget super.child,
    super.key,
  });

  final double mostExtraWidth;

  @override
  RenderWordSafeBox createRenderObject(BuildContext context) {
    return RenderWordSafeBox(mostExtraWidth);
  }

  @override
  void updateRenderObject(
    BuildContext context,
    RenderWordSafeBox renderObject,
  ) {
    renderObject.mostExtraWidth = mostExtraWidth;
  }
}

class RenderWordSafeBox extends RenderProxyBox {
  RenderWordSafeBox(this._mostExtraWidth);

  double _mostExtraWidth;

  double get mostExtraWidth => _mostExtraWidth;

  set mostExtraWidth(double width) {
    if (width != _mostExtraWidth) {
      _mostExtraWidth = width;
      markNeedsLayout();
    }
  }

  @override
  void performLayout() {
    final RenderBox content = child!;
    final double longestWord = content.getMinIntrinsicWidth(double.infinity);
    final double contentWidth = min(
      max(constraints.maxWidth, longestWord),
      constraints.maxWidth + _mostExtraWidth,
    );
    content.layout(
      constraints.copyWith(minWidth: 0, maxWidth: contentWidth),
      parentUsesSize: true,
    );
    size = constraints.constrain(content.size);
  }
}
