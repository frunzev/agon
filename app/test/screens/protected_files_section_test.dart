import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/rules/default_protected_patterns.dart';
import 'package:agent_orchestration/screens/settings.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/widgets/page_section.dart';
import 'package:agent_orchestration/widgets/tab_strip.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/random_inputs.dart';

import 'protected_files_section_steps.dart';

const String _resetLabel = 'Reset to defaults';

void main() {
  testWidgets('test_protected_files_section_property_lists_every_pattern', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9941);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<String> patterns = randomPatterns(random, least: 0);
      await openProtectedFilesSettings(tester, patterns: patterns);

      for (final String pattern in patterns) {
        final Finder shown = findInSection(find.text(pattern));
        expect(shown, findsOneWidget, reason: pattern);

        final Text text = tester.widget<Text>(shown);
        expect(text.style?.fontFamily, AppFontFamilies.monospace);
      }
      expect(
        findInSection(find.text(removePatternLabel)),
        findsNWidgets(patterns.length),
      );
    }
  });

  testWidgets('the files tab shows only its section', (
    WidgetTester tester,
  ) async {
    await openProtectedFilesSettings(
      tester,
      patterns: defaultProtectedPatterns,
    );

    final Rect tabs = tester.getRect(find.byType(TabStrip));
    final Rect section = tester.getRect(find.byType(ProtectedFilesSection));
    expect(section.top, greaterThan(tabs.bottom));
    expect(find.byType(PageSection), findsOneWidget);
    expect(find.byType(AppServerSection), findsNothing);
    expect(find.byType(WorkspaceApprovalPolicySection), findsNothing);
    expect(find.textContaining('Claude Code refuses them'), findsOneWidget);
  });

  testWidgets('test_reset_protected_files_property_restores_the_defaults', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9945);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<String> patterns = randomPatterns(random, least: 0);
      final FakeWorkspaceRepository repository =
          await openProtectedFilesSettings(tester, patterns: patterns);

      await tapVisible(tester, findInSection(find.text(_resetLabel)));
      await pumpFrames(tester);

      expect(readSavedPatterns(repository), defaultProtectedPatterns);
      for (final String pattern in defaultProtectedPatterns) {
        expect(findInSection(find.text(pattern)), findsOneWidget);
      }
    }
  });
}
