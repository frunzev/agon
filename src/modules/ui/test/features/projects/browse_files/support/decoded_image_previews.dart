import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/image_preview.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../../../support/widget_harness.dart';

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
