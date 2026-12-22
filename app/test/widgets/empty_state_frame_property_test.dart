import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/widgets/empty_state_frame.dart';

import '../support/random_inputs.dart';
import '../support/widget_harness.dart';

const int _mostChildren = 4;

Key _childKey(int index) => ValueKey<int>(index);

void main() {
  testWidgets('test_empty_state_frame_property_title_leads_and_children_'
      'follow_in_order_with_even_gaps', (WidgetTester tester) async {
    final Random random = seededRandom(1193401);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String title = 'Title ${randomWordPhrase(random)}';
      final int childCount = random.nextInt(_mostChildren + 1);
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: EmptyStateFrame(
          title: title,
          titleStyle: AppTextStyles.heading,
          children: <Widget>[
            for (int index = 0; index < childCount; index += 1)
              SizedBox(key: _childKey(index), height: 10),
          ],
        ),
      );

      double previousBottom = tester.getRect(find.text(title)).bottom;
      for (int index = 0; index < childCount; index += 1) {
        final Rect childBox = tester.getRect(find.byKey(_childKey(index)));
        expect(childBox.top - previousBottom, AppSpacing.space3);
        previousBottom = childBox.bottom;
      }

      final Finder header = find.byWidgetPredicate(
        (Widget widget) =>
            widget is Semantics && widget.properties.header == true,
      );
      expect(
        find.descendant(of: header, matching: find.text(title)),
        findsOneWidget,
      );
      expect(tester.takeException(), isNull);
    }
  });
}
