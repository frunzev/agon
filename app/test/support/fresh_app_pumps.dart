import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'random_inputs.dart';
import 'widget_harness.dart';

Future<void> pumpInFreshAppAtRandomWidth(
  WidgetTester tester, {
  required Random random,
  required Widget child,
}) async {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  useViewSize(tester, Size(width, desktopHeight));
  await tester.pumpWidget(const SizedBox.shrink());
  await tester.pumpWidget(
    wrapInApp(child, platform: platformMeantByWidth(width)),
  );
}
