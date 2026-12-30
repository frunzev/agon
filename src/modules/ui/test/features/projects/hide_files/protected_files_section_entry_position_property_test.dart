import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/rules/support/protected_pattern_inputs.dart';
import '../../../support/random_inputs.dart';
import '../../main_window/settings/support/protected_files_section_harness.dart';

List<Rect> _readPatternRects(WidgetTester tester, List<String> patterns) {
  final List<Rect> patternRects = <Rect>[];
  for (final String pattern in patterns) {
    patternRects.add(tester.getRect(find.text(pattern)));
  }
  return patternRects;
}

Future<List<String>> _pumpRandomPatterns(
  WidgetTester tester,
  Random random,
) async {
  final List<String> patterns = randomDistinctPatterns(random);
  await pumpProtectedFiles(
    tester,
    width: randomSectionWidth(random),
    repository: await buildRepositoryWithPatterns(patterns),
  );
  return patterns;
}

void main() {
  testWidgets(
    'test_build_entry_row_property_pattern_field_sits_below_every_pattern',
    (WidgetTester tester) async {
      final Random random = seededRandom(311001);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final List<String> patterns = await _pumpRandomPatterns(
          tester,
          random,
        );

        final Rect fieldRect = tester.getRect(
          findInProtectedFiles(find.byType(TextField)),
        );
        for (final Rect patternRect in _readPatternRects(tester, patterns)) {
          expect(patternRect.bottom, lessThanOrEqualTo(fieldRect.top));
        }
      }
    },
  );

  testWidgets(
    'test_build_entry_row_property_add_button_sits_below_every_pattern',
    (WidgetTester tester) async {
      final Random random = seededRandom(311002);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final List<String> patterns = await _pumpRandomPatterns(
          tester,
          random,
        );

        final Rect addRect = tester.getRect(
          findPatternButton(addPatternLabel),
        );
        for (final Rect patternRect in _readPatternRects(tester, patterns)) {
          expect(patternRect.bottom, lessThanOrEqualTo(addRect.top));
        }
      }
    },
  );

  testWidgets(
    'test_build_entry_row_property_pattern_field_follows_the_section_note',
    (WidgetTester tester) async {
      final Random random = seededRandom(311003);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await pumpProtectedFiles(
          tester,
          width: randomSectionWidth(random),
          repository: await buildRepositoryWithPatterns(
            randomStoredPatterns(random),
          ),
        );

        final Rect noteRect = tester.getRect(find.text(protectedFilesNote));
        final Rect fieldRect = tester.getRect(
          findInProtectedFiles(find.byType(TextField)),
        );
        expect(noteRect.bottom, lessThanOrEqualTo(fieldRect.top));
      }
    },
  );
}
