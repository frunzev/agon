import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_actions.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const double _actionHeight = 32;
const double _narrowestAction = 20;
const double _widestAction = 120;
const int _mostActions = 4;

List<Widget> _randomActions(Random random) {
  final int actionCount = 1 + random.nextInt(_mostActions);
  return <Widget>[
    for (int i = 0; i < actionCount; i += 1)
      SizedBox(
        key: ValueKey<int>(i),
        width: randomWidth(
          random,
          least: _narrowestAction,
          most: _widestAction,
        ),
        height: _actionHeight,
      ),
  ];
}

List<Rect> _readActionRects(WidgetTester tester, List<Widget> actions) {
  return <Rect>[
    for (final Widget action in actions)
      tester.getRect(find.byKey(action.key!)),
  ];
}

void main() {
  testWidgets('test_row_actions_property_own_width_holds_one_line', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Widget> actions = _randomActions(random);
      await pumpScrollableAtWidth(
        tester,
        width: desktopWidth,
        child: Center(
          child: IntrinsicWidth(child: RowActions(actions: actions)),
        ),
      );

      final List<Rect> rects = _readActionRects(tester, actions);
      for (int next = 1; next < rects.length; next += 1) {
        expect(rects[next].top, rects.first.top);
        expect(
          rects[next].left - rects[next - 1].right,
          closeTo(AppSpacing.space2, 0.01),
        );
      }
    }
  });

  testWidgets('test_row_actions_property_a_narrow_row_keeps_every_action', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270402);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Widget> actions = _randomActions(random);
      final double width = randomWidth(
        random,
        least: _widestAction + AppSpacing.space2,
        most: _widestAction * 2,
      );
      await pumpScrollableAtWidth(
        tester,
        width: desktopWidth,
        child: Align(
          alignment: Alignment.topLeft,
          child: SizedBox(
            width: width,
            child: RowActions(actions: actions),
          ),
        ),
      );

      expect(tester.takeException(), isNull);
      for (final Rect rect in _readActionRects(tester, actions)) {
        expect(rect.left, greaterThanOrEqualTo(0));
        expect(rect.right, lessThanOrEqualTo(width + 0.01));
      }
    }
  });
}
