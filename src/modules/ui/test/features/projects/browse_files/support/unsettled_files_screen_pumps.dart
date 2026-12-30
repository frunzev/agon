import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/widget_harness.dart';

Future<void> pumpFilesScreenUnsettled(
  WidgetTester tester, {
  required Size size,
  required Widget screen,
}) async {
  useViewSize(tester, size);
  await tester.pumpWidget(
    wrapInApp(screen, platform: platformMeantByWidth(size.width)),
  );
}
