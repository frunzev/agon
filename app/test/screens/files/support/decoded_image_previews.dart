import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/files/image_preview.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const Duration _decodingTime = Duration(milliseconds: 200);

Future<double> pumpAndDecodePreview(
  WidgetTester tester,
  Random random,
  ImagePreview preview,
) async {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  await pumpScrollableAtWidth(tester, width: width, child: preview);
  await tester.runAsync(() => Future<void>.delayed(_decodingTime));
  await tester.pump();
  expect(tester.takeException(), isNull, reason: 'width $width');
  return width;
}
