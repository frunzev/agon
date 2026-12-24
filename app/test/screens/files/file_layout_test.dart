import 'dart:math';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/sized_file_pickers.dart';

void main() {
  testWidgets('test_file_pickers_property_repository_hugs_its_content', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2801);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(random, least: 320, most: 1600);
      final double repositoryWidth = randomWidth(
        random,
        least: 0,
        most: width * 2,
      );
      await pumpSizedFilePickers(
        tester,
        width: width,
        repositoryWidth: repositoryWidth,
      );

      final Rect repository = tester.getRect(find.byKey(repositoryPickerKey));
      final Rect branch = tester.getRect(find.byKey(branchPickerKey));
      final double widest = (width - AppSpacing.space1) / 2;
      expect(repository.width, closeTo(min(repositoryWidth, widest), 0.01));
      expect(branch.left - repository.right, closeTo(AppSpacing.space1, 0.01));
      expect(branch.right, lessThanOrEqualTo(width + 0.01));
    }
  });
}
