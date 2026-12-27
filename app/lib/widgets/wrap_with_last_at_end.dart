import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

class WrapWithLastAtEnd extends Wrap {
  const WrapWithLastAtEnd({
    required super.spacing,
    required super.runSpacing,
    required super.children,
    super.key,
  });

  @override
  RenderWrapWithLastAtEnd createRenderObject(BuildContext context) {
    return RenderWrapWithLastAtEnd(
      spacing: spacing,
      runSpacing: runSpacing,
      textDirection: Directionality.of(context),
    );
  }
}

class RenderWrapWithLastAtEnd extends RenderWrap {
  RenderWrapWithLastAtEnd({
    required super.spacing,
    required super.runSpacing,
    required super.textDirection,
  });

  @override
  void performLayout() {
    super.performLayout();
    if (childCount < 2) {
      return;
    }

    final RenderBox last = lastChild!;
    final WrapParentData lastPlace = last.parentData! as WrapParentData;
    lastPlace.offset = Offset(
      size.width - last.size.width,
      lastPlace.offset.dy,
    );
  }
}
