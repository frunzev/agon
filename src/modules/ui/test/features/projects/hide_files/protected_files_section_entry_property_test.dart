import 'dart:math';

import 'package:agent_orchestration/features/projects/hide_files/protected_files_section.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/rules/support/protected_pattern_inputs.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import '../../main_window/settings/support/protected_files_section_harness.dart';
import '../../main_window/settings/support/protected_files_section_steps.dart';

Future<void> _pumpListeningSection(
  WidgetTester tester, {
  required double width,
  required FakeWorkspaceRepository repository,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(
    tester,
    width: width,
    child: ListenableBuilder(
      listenable: repository,
      builder: (BuildContext context, Widget? child) =>
          ProtectedFilesSection(workspaceRepository: repository),
    ),
  );
}

Future<double> _pumpEmptySectionAtRandomWidth(
  WidgetTester tester,
  Random random,
) async {
  final double width = randomSectionWidth(random);
  await pumpProtectedFiles(
    tester,
    width: width,
    repository: await buildRepositoryWithPatterns(const <String>[]),
  );
  return width;
}

void main() {
  testWidgets('test_read_patterns_property_shows_the_latest_saved_list', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310941);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeWorkspaceRepository repository =
          await buildRepositoryWithPatterns(randomStoredPatterns(random));
      await _pumpListeningSection(
        tester,
        width: randomSectionWidth(random),
        repository: repository,
      );
      final List<String> changed = randomDistinctPatterns(random);

      await repository.saveProtectedFiles(
        workspaceId: GalleryWorkspaceIds.acme,
        patterns: changed,
      );
      await tester.pump();

      expect(findRemoveButtons(), findsNWidgets(changed.length));
      expect(readShownPatterns(changed), changed);
    }
  });

  testWidgets('test_read_patterns_property_follows_a_workspace_switch', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310942);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeWorkspaceRepository repository =
          await buildRepositoryWithPatterns(randomStoredPatterns(random));
      final List<String> personalPatterns = randomDistinctPatterns(random);
      await repository.saveProtectedFiles(
        workspaceId: GalleryWorkspaceIds.personal,
        patterns: personalPatterns,
      );
      await _pumpListeningSection(
        tester,
        width: randomSectionWidth(random),
        repository: repository,
      );

      await repository.switchWorkspace(GalleryWorkspaceIds.personal);
      await tester.pump();

      expect(readShownPatterns(personalPatterns), personalPatterns);
      expect(findRemoveButtons(), findsNWidgets(personalPatterns.length));
    }
  });

  testWidgets('test_read_patterns_property_add_appends_to_the_latest_list', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310943);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeWorkspaceRepository repository = await pumpSectionWithPatterns(
        tester,
        random: random,
        patterns: randomStoredPatterns(random),
      );
      final List<String> changedElsewhere = randomDistinctPatterns(random);
      await repository.saveProtectedFiles(
        workspaceId: GalleryWorkspaceIds.acme,
        patterns: changedElsewhere,
      );
      final String added = 'added-$i/${randomPatternName(random)}';

      await typeAndAddPattern(tester, added);

      expect(readSavedPatterns(repository), <String>[
        ...changedElsewhere,
        added,
      ]);
    }
  });

  testWidgets('test_build_entry_row_property_add_button_has_control_height', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310944);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await _pumpEmptySectionAtRandomWidth(
        tester,
        random,
      );

      final double expectedHeight = AppSizes.controlHeightFor(
        densityMeantByWidth(width),
      );
      final Size button = tester.getSize(findPatternButton(addPatternLabel));
      expect(button.height, closeTo(expectedHeight, 0.01), reason: '$width');
    }
  });

  testWidgets('test_build_entry_row_property_field_reads_as_on_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310945);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpSectionWithPatterns(
        tester,
        random: random,
        patterns: const <String>[],
      );

      final TextField field = tester.widget<TextField>(
        findInProtectedFiles(find.byType(TextField)),
      );
      expect(field.autocorrect, isFalse);
      expect(field.enableSuggestions, isFalse);
      final Text hint = tester.widget<Text>(find.text(protectedFilesHint));
      expect(field.style?.fontFamily, isNot(AppFontFamilies.monospace));
      expect(hint.style?.fontFamily, isNot(AppFontFamilies.monospace));
    }
  });

  testWidgets('test_build_entry_row_property_field_and_button_fit_the_width', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310946);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await _pumpEmptySectionAtRandomWidth(
        tester,
        random,
      );

      final Rect field = tester.getRect(
        findInProtectedFiles(find.byType(TextField)),
      );
      final Rect button = tester.getRect(findPatternButton(addPatternLabel));
      expect(field.right, lessThanOrEqualTo(button.left), reason: '$width');
      expect(button.right, lessThanOrEqualTo(width), reason: '$width');
      expect(field.left, greaterThanOrEqualTo(0), reason: '$width');
    }
  });
}
