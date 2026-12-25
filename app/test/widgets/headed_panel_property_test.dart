import 'dart:math';

import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/widgets/headed_panel.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import '../support/widget_harness.dart';

void main() {
  testWidgets('test_headed_panel_property_title_and_actions_top_the_body', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142041);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int actionCount = random.nextInt(3);
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: HeadedPanel(
          icon: pickOne(random, AppIconKind.values),
          title: const Text('title'),
          actions: <Widget>[
            for (int j = 0; j < actionCount; j += 1) Text('go $j'),
          ],
          body: Text('body ${randomText(random)}'),
        ),
      );

      expect(tester.takeException(), isNull);
      final Rect title = tester.getRect(find.text('title'));
      final Rect body = tester.getRect(find.textContaining('body '));
      expect(title.bottom, lessThanOrEqualTo(body.top));
      for (int j = 0; j < actionCount; j += 1) {
        final Rect action = tester.getRect(find.text('go $j'));
        expect(action.left, greaterThanOrEqualTo(title.right));
        expect(action.bottom, lessThanOrEqualTo(body.top));
      }
    }
  });
}
