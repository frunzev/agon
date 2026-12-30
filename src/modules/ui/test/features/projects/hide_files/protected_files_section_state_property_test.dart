import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/rules/support/protected_pattern_inputs.dart';
import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../main_window/settings/support/protected_files_section_harness.dart';
import '../../main_window/settings/support/protected_files_section_steps.dart';
import '../../main_window/settings/support/random_protected_files_changes.dart';

TextField _readEntryField(WidgetTester tester) {
  return tester.widget<TextField>(
    findInProtectedFiles(find.byType(TextField)),
  );
}

Future<HeldProtectedFilesRepository> _pumpHeldSection(
  WidgetTester tester,
  Random random,
) {
  return pumpHeldSectionWithPatterns(
    tester,
    random: random,
    patterns: randomDistinctPatterns(random),
  );
}

Future<void> _addPatternToRefusingSection(
  WidgetTester tester,
  Random random,
  int position,
) async {
  final Object refusal = randomExplainedRefusal(random, position);
  await pumpFailingSection(
    tester,
    random: random,
    inner: await buildRepositoryWithPatterns(const <String>[]),
    failure: refusal,
  );
  await typeAndAddPattern(tester, randomValidPattern(random));
}

void main() {
  testWidgets('test_dispose_property_leaving_mid_save_throws_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310961);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final HeldProtectedFilesRepository repository = await _pumpHeldSection(
        tester,
        random,
      );
      await startRandomPatternChange(tester, random);

      await tester.pumpWidget(const SizedBox.shrink());
      repository.releaseChanges();
      await tester.pump();

      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_dispose_property_leaving_mid_refusal_throws_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310962);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final HeldProtectedFilesRepository repository = await _pumpHeldSection(
        tester,
        random,
      );
      final String refused = pickOne(random, readSavedPatterns(repository));

      await typeAndAddPattern(tester, '$refused/');
      await tester.pumpWidget(const SizedBox.shrink());
      repository.releaseChanges();
      await tester.pump();

      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_dispose_property_releases_the_entry_controller', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310963);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpProtectedFiles(
        tester,
        width: randomSectionWidth(random),
        repository: await buildRepositoryWithPatterns(const <String>[]),
      );
      final TextEditingController controller = _readEntryField(tester)
          .controller!;

      await tester.pumpWidget(const SizedBox.shrink());

      expect(() => controller.addListener(() {}), throwsFlutterError);
    }
  });

  testWidgets('test_when_idle_property_every_action_is_off_while_saving', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310964);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final HeldProtectedFilesRepository repository = await _pumpHeldSection(
        tester,
        random,
      );

      await startRandomPatternChange(tester, random);

      for (final VoidCallback? action in readSectionButtonActions(tester)) {
        expect(action, isNull);
      }
      expect(_readEntryField(tester).onSubmitted, isNull);
      repository.releaseChanges();
      await pumpFrames(tester);
    }
  });

  testWidgets('test_when_idle_property_actions_come_back_after_the_change', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310965);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final HeldProtectedFilesRepository repository = await _pumpHeldSection(
        tester,
        random,
      );
      await startRandomPatternChange(tester, random);

      repository.releaseChanges();
      await pumpFrames(tester);

      for (final VoidCallback? action in readSectionButtonActions(tester)) {
        expect(action, isNotNull);
      }
      expect(_readEntryField(tester).onSubmitted, isNotNull);
    }
  });

  testWidgets('test_when_idle_property_taps_while_saving_send_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310966);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final HeldProtectedFilesRepository repository = await _pumpHeldSection(
        tester,
        random,
      );
      await startRandomPatternChange(tester, random);
      final int changesBefore = repository.saveCount + repository.resetCount;

      final int extraTapCount = 1 + random.nextInt(3);
      for (int tap = 0; tap < extraTapCount; tap += 1) {
        await startRandomPatternChange(tester, random);
      }

      expect(repository.saveCount + repository.resetCount, changesBefore);
      expect(changesBefore, 1);
      repository.releaseChanges();
      await pumpFrames(tester);
    }
  });

  testWidgets('test_clear_problem_property_typing_clears_the_problem', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310967);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _addPatternToRefusingSection(tester, random, i);
      expect(readShownProblem(tester), isNotNull);

      await typeIntoPatternEntry(tester, randomText(random));

      expect(readShownProblem(tester), isNull);
    }
  });

  testWidgets('test_clear_problem_property_problem_stays_until_typing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310968);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _addPatternToRefusingSection(tester, random, i);
      final String? shown = readShownProblem(tester);

      await pumpFrames(tester);

      expect(shown, isNotNull);
      expect(readShownProblem(tester), shown);
      expect(find.text(shown!), findsOneWidget);
    }
  });

  testWidgets('test_clear_problem_property_typing_alone_saves_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310969);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final HeldProtectedFilesRepository repository = await _pumpHeldSection(
        tester,
        random,
      );

      await typeIntoPatternEntry(tester, randomText(random));
      await typeIntoPatternEntry(tester, randomText(random));

      expect(repository.saveCount + repository.resetCount, 0);
      expect(readShownProblem(tester), isNull);
      expect(tester.takeException(), isNull);
    }
  });
}
