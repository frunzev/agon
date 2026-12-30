import 'package:agent_orchestration/features/agents/talk_with_agon/agon_work_screen.dart';
import 'package:agent_orchestration/shared/widgets/blinking_cursor.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

const double _tolerance = 0.5;

void expectInSightOfPage(WidgetTester tester, Finder place) {
  final Rect page = tester.getRect(find.byType(AgonWorkScreen));
  final Rect shown = tester.getRect(place);
  final String reason = '$shown on the page $page';

  expect(shown.height, greaterThan(0), reason: reason);
  expect(
    shown.top,
    greaterThanOrEqualTo(page.top - _tolerance),
    reason: reason,
  );
  expect(
    shown.bottom,
    lessThanOrEqualTo(page.bottom + _tolerance),
    reason: reason,
  );
}

void expectNewestWordsInSight(WidgetTester tester) {
  final Finder cursors = find.descendant(
    of: find.byType(AgonWorkScreen),
    matching: find.byType(BlinkingCursor),
  );
  if (cursors.evaluate().isNotEmpty) {
    expectInSightOfPage(tester, cursors.last);
  }
}
