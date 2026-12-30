import 'dart:math';

import 'package:agent_orchestration/features/main_window/notices/self_closing_notice.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const Key _noticeKey = ValueKey<String>('notice');
const Duration _moment = Duration(milliseconds: 1);

Future<void> _pumpNotice(WidgetTester tester, VoidCallback onClosed) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await tester.pumpWidget(
    wrapInApp(
      Center(
        child: SelfClosingNotice(
          onClosed: onClosed,
          child: const SizedBox.square(key: _noticeKey, dimension: 100),
        ),
      ),
      platform: desktopPlatform,
    ),
  );
}

void main() {
  testWidgets('test_self_closing_notice_property_closes_once_after_its_time', (
    WidgetTester tester,
  ) async {
    int closedCount = 0;
    await _pumpNotice(tester, () => closedCount += 1);

    await tester.pump(noticeTime - _moment);
    expect(closedCount, 0);
    await tester.pump(_moment);
    expect(closedCount, 1);
    await tester.pump(noticeTime * 2);
    expect(closedCount, 1);
  });

  testWidgets('test_self_closing_notice_property_waits_for_the_pointer', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(67101);
    final TestGesture pointer = await tester.createGesture(
      kind: PointerDeviceKind.mouse,
    );
    await pointer.addPointer(location: Offset.zero);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      int closedCount = 0;
      await _pumpNotice(tester, () => closedCount += 1);
      await tester.pump(noticeTime * random.nextDouble());
      await pointer.moveTo(tester.getCenter(find.byKey(_noticeKey)));
      await tester.pump(noticeTime * (1 + random.nextInt(5)));
      expect(closedCount, 0);

      await pointer.moveTo(Offset.zero);
      await tester.pump(noticeTime - _moment);
      expect(closedCount, 0);
      await tester.pump(_moment);
      expect(closedCount, 1);
    }
  });

  testWidgets('test_self_closing_notice_property_a_removed_notice_is_silent', (
    WidgetTester tester,
  ) async {
    int closedCount = 0;
    await _pumpNotice(tester, () => closedCount += 1);
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump(noticeTime * 2);

    expect(closedCount, 0);
  });
}
