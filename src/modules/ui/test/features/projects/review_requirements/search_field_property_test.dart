import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/search_field.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

void main() {
  testWidgets('test_search_field_property_reports_what_is_typed', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1500601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String initialText = randomWordPhrase(random);
      final String typedText = '$initialText ${random.nextInt(1000)}';
      final List<String> reported = <String>[];
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: SearchField(
          initialText: initialText,
          hintText: 'Search',
          onChanged: reported.add,
        ),
      );
      expect(find.text(initialText), findsOneWidget);
      expect(tester.getTopLeft(find.byType(AppIcon)).dx, AppSpacing.space3);

      await tester.enterText(find.byType(TextField), typedText);

      expect(reported, <String>[typedText]);
      expect(
        tester.widget<AppIcon>(find.byType(AppIcon)).kind,
        AppIconKind.search,
      );
    }
  });
}
