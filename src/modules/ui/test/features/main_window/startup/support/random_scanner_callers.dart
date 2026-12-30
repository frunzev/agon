import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import 'scanner_page_scene.dart';

Future<ScanRecord> pumpRandomScannerCaller(
  WidgetTester tester,
  Random random,
) {
  return pumpScannerCaller(
    tester,
    size: randomScannerWindowSize(random),
    place: pickOne(random, ScannerCallerPlace.values),
  );
}

Future<ScanRecord> openScannerFromRandomCaller(
  WidgetTester tester,
  Random random,
) async {
  final ScanRecord record = await pumpRandomScannerCaller(tester, random);
  await openScannerPage(tester);
  return record;
}

Future<void> cancelScanner(WidgetTester tester) async {
  await tester.tap(find.text(cancelLabel));
  await settleRoutes(tester);
}
