import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/widgets.dart';

const double _maximumHeight = 384;
const double _minimumWidth = 240;
const double _maximumWidth = 352;
const double _gapBelowAnchor = AppSpacing.space1;
const double _gapAboveAnchor = AppSpacing.space2;
const double _windowMargin = AppSpacing.space2;

final class BottomEdgeMenuPlacement extends SingleChildLayoutDelegate {
  const BottomEdgeMenuPlacement();

  @override
  BoxConstraints getConstraintsForChild(BoxConstraints constraints) {
    return BoxConstraints(
      minWidth: constraints.maxWidth,
      maxWidth: constraints.maxWidth,
      maxHeight: min(_maximumHeight, constraints.maxHeight),
    );
  }

  @override
  Offset getPositionForChild(Size size, Size childSize) {
    return Offset(0, size.height - childSize.height);
  }

  @override
  bool shouldRelayout(BottomEdgeMenuPlacement oldDelegate) => false;
}

final class AnchoredMenuPlacement extends SingleChildLayoutDelegate {
  const AnchoredMenuPlacement({required this.anchor});

  final Rect anchor;

  @override
  BoxConstraints getConstraintsForChild(BoxConstraints constraints) {
    final double roomForWidth = constraints.maxWidth - _windowMargin * 2;
    final double roomForHeight = constraints.maxHeight - _windowMargin * 2;
    final double minimumWidth = min(
      max(anchor.width, _minimumWidth),
      roomForWidth,
    );

    return BoxConstraints(
      minWidth: minimumWidth,
      maxWidth: max(minimumWidth, min(_maximumWidth, roomForWidth)),
      maxHeight: min(_maximumHeight, roomForHeight),
    );
  }

  @override
  Offset getPositionForChild(Size size, Size childSize) {
    return Offset(
      _chooseLeft(size.width, childSize.width),
      _chooseTop(size.height, childSize.height),
    );
  }

  double _chooseLeft(double windowWidth, double menuWidth) {
    final double furthestLeft = windowWidth - _windowMargin - menuWidth;
    if (anchor.left <= furthestLeft) {
      return max(anchor.left, _windowMargin);
    }
    return max(min(anchor.right - menuWidth, furthestLeft), _windowMargin);
  }

  double _chooseTop(double windowHeight, double menuHeight) {
    final double lowestTop = windowHeight - _windowMargin - menuHeight;
    final double topBelow = anchor.bottom + _gapBelowAnchor;
    if (topBelow <= lowestTop) {
      return max(topBelow, _windowMargin);
    }

    final double topAbove = anchor.top - _gapAboveAnchor - menuHeight;
    return max(min(topAbove, lowestTop), _windowMargin);
  }

  @override
  bool shouldRelayout(AnchoredMenuPlacement oldDelegate) {
    return oldDelegate.anchor != anchor;
  }
}
