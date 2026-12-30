import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/widgets.dart';

const double _newestMessageReach = AppSpacing.space5;

class ReadingPositionPhysics extends ScrollPhysics {
  const ReadingPositionPhysics({super.parent});

  @override
  ReadingPositionPhysics applyTo(ScrollPhysics? ancestor) {
    return ReadingPositionPhysics(parent: buildParent(ancestor));
  }

  @override
  double adjustPositionForNewDimensions({
    required ScrollMetrics oldPosition,
    required ScrollMetrics newPosition,
    required bool isScrolling,
    required double velocity,
  }) {
    final double keptPosition = super.adjustPositionForNewDimensions(
      oldPosition: oldPosition,
      newPosition: newPosition,
      isScrolling: isScrolling,
      velocity: velocity,
    );
    if (newPosition.pixels <= _newestMessageReach) {
      return keptPosition;
    }

    final double growth =
        newPosition.maxScrollExtent - oldPosition.maxScrollExtent;
    return max(0, keptPosition + growth);
  }
}
