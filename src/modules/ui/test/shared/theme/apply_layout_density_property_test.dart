import 'dart:math';

import 'package:agent_orchestration/shared/theme/apply_layout_density.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

void main() {
  testWidgets('test_apply_layout_density_property_refuses_an_app_without_a_'
      'page', (WidgetTester tester) async {
    final Random random = seededRandom(7301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TargetPlatform platform = pickOne(random, TargetPlatform.values);

      await tester.pumpWidget(const SizedBox());
      await tester.pumpWidget(
        MaterialApp(
          theme: ThemeData(platform: platform),
          builder: applyLayoutDensity,
        ),
      );

      expect(tester.takeException(), isArgumentError, reason: platform.name);
    }
  });
}
