import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/shared/widgets/kept_in_view.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

typedef _Heights = ({double above, double place, double below});

const Key _place = ValueKey<String>('place');
const double _viewHeight = 400;
const double _mostAround = 3000;
const double _tolerance = 0.5;

_Heights _randomHeights(Random random) {
  return (
    above: randomWidth(random, least: 1, most: _mostAround),
    place: randomWidth(random, least: 1, most: _viewHeight),
    below: randomWidth(random, least: 1, most: _mostAround),
  );
}

Future<void> _pumpView(WidgetTester tester, _Heights heights) async {
  await tester.pumpWidget(
    wrapInApp(
      Align(
        alignment: Alignment.topLeft,
        child: SizedBox(
          width: phoneWidth,
          height: _viewHeight,
          child: SingleChildScrollView(
            child: Column(
              children: <Widget>[
                SizedBox(height: heights.above),
                KeptInView(
                  child: SizedBox(key: _place, height: heights.place),
                ),
                SizedBox(height: heights.below),
              ],
            ),
          ),
        ),
      ),
      platform: desktopPlatform,
    ),
  );
  await tester.pump();
}

void main() {
  testWidgets('test_kept_in_view_build_property_a_new_end_is_in_sight', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270295);

    for (int i = 0; i < propertyIterations; i += 1) {
      await _pumpView(tester, _randomHeights(random));

      final Rect place = tester.getRect(find.byKey(_place));
      final double newestPart = min(place.height, CanvasMetrics.nodeHeight);
      expect(place.bottom, greaterThanOrEqualTo(newestPart - _tolerance));
      expect(place.bottom, lessThanOrEqualTo(_viewHeight + _tolerance));
    }
  });

  testWidgets('test_kept_in_view_build_property_an_old_end_moves_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270296);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _Heights heights = _randomHeights(random);
      await _pumpView(tester, heights);
      final ScrollPosition position = tester
          .state<ScrollableState>(find.byType(Scrollable))
          .position;
      final double chosenByUser =
          random.nextDouble() * position.maxScrollExtent;
      position.jumpTo(chosenByUser);
      await _pumpView(tester, heights);

      expect(position.pixels, chosenByUser);
    }
  });
}
