import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/rules/support/protected_pattern_inputs.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../main_window/settings/support/protected_files_section_harness.dart';
import '../../main_window/settings/support/protected_files_section_steps.dart';
import '../../main_window/settings/support/random_protected_files_changes.dart';

void main() {
  testWidgets('test_apply_change_property_refusal_shown_and_list_unchanged', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310970);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<String> patterns = randomDistinctPatterns(random);
      final FakeWorkspaceRepository inner = await buildRepositoryWithPatterns(
        patterns,
      );
      final Object refusal = randomExplainedRefusal(random, i);
      await pumpFailingSection(
        tester,
        random: random,
        inner: inner,
        failure: refusal,
      );

      await startRandomPatternChange(tester, random);

      expect(readShownProblem(tester), describeProblemForPeople(refusal));
      expect(readSavedPatterns(inner), patterns);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_apply_change_property_unexplained_problem_escapes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310971);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpFailingSection(
        tester,
        random: random,
        inner: await buildRepositoryWithPatterns(
          randomDistinctPatterns(random),
        ),
        failure: FormatException('broken reply $i'),
      );
      final List<Object> escaped = <Object>[];

      await runZonedGuarded<Future<void>>(
        () => startRandomPatternChange(tester, random),
        (Object problem, StackTrace _) => escaped.add(problem),
      );
      await pumpFrames(tester);

      expect(escaped, <Matcher>[isA<FormatException>()]);
      expect(readShownProblem(tester), isNull);
      for (final VoidCallback? action in readSectionButtonActions(tester)) {
        expect(action, isNotNull);
      }
    }
  });

  testWidgets('test_apply_change_property_success_clears_an_old_problem', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310972);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<String> patterns = randomDistinctPatterns(random);
      await pumpSectionWithPatterns(
        tester,
        random: random,
        patterns: patterns,
      );
      await typeAndAddPattern(tester, pickOne(random, patterns));
      expect(readShownProblem(tester), isNotNull);

      await tapPatternButton(tester, findPatternButton(resetPatternsLabel));

      expect(readShownProblem(tester), isNull);
    }
  });
}
