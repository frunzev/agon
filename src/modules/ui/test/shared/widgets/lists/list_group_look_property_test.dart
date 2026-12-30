import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_group.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';

const String _longLabel =
    'A user sees every requirement of a project and signs what is ready';
const String _shortLabel = 'Finished';
const double _widestPhone = 480;
const double _tolerance = 0.5;

void main() {
  testWidgets('test_list_group_property_the_count_stands_on_the_first_line', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270411);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String label = i.isEven ? _longLabel : _shortLabel;
      final int count = random.nextInt(100);
      await pumpAtRandomWidth(
        tester,
        random,
        child: ListGroup(label: label, count: count, list: const SizedBox()),
        most: _widestPhone,
      );

      final Rect name = tester.getRect(find.text(label));
      final Rect amount = tester.getRect(find.text('$count'));
      expect(amount.top, closeTo(name.top, _tolerance));
      expect(amount.left - name.right, closeTo(AppSpacing.space2, _tolerance));
    }
  });
}
