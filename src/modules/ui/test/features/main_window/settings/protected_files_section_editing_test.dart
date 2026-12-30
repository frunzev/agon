import 'dart:math';

import 'package:agent_orchestration/features/projects/hide_files/protected_files_section.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/protected_files_repositories.dart';
import '../../../support/random_inputs.dart';
import '../../../support/server_group_repositories.dart';
import '../../../support/widget_harness.dart';
import 'protected_files_section_steps.dart';

typedef _RemovedPattern = ({
  FakeWorkspaceRepository repository,
  String removed,
  List<String> others,
});

Future<_RemovedPattern> _openAndRemoveRandomPattern(
  WidgetTester tester,
  Random random,
) async {
  final List<String> patterns = randomPatterns(random, least: 1);
  final int removedIndex = random.nextInt(patterns.length);
  final String removed = patterns[removedIndex];
  final FakeWorkspaceRepository repository = await openProtectedFilesSettings(
    tester,
    patterns: patterns,
  );

  await removeProtectedPattern(tester, removedIndex);

  final List<String> others = <String>[
    for (final String pattern in patterns)
      if (pattern != removed) pattern,
  ];
  return (repository: repository, removed: removed, others: others);
}

void main() {
  testWidgets('test_add_pattern_property_saves_the_pattern_last', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9942);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<String> patterns = randomPatterns(random, least: 0);
      final String added = 'added/$i/*.key';
      final FakeWorkspaceRepository repository =
          await openProtectedFilesSettings(tester, patterns: patterns);

      final String typed =
          '${randomPadding(random)}$added${randomPadding(random)}';
      await addProtectedPattern(tester, typed);

      expect(readSavedPatterns(repository), <String>[...patterns, added]);
      expect(findInSection(find.text(added)), findsOneWidget);
      expect(
        tester
            .widget<TextField>(findInSection(find.byType(TextField)))
            .controller
            ?.text,
        isEmpty,
      );
    }
  });

  testWidgets('test_add_pattern_property_ignores_blank_refuses_listed_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9943);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<String> patterns = randomPatterns(random, least: 1);
      final FakeWorkspaceRepository repository =
          await openProtectedFilesSettings(tester, patterns: patterns);
      int saveCount = 0;
      repository.addListener(() => saveCount += 1);

      final String listed = pickOne(random, patterns);
      final bool typesBlank = random.nextBool();
      final String typed = typesBlank
          ? randomPadding(random)
          : '${randomPadding(random)}$listed${randomPadding(random)}';
      await addProtectedPattern(tester, typed);

      expect(saveCount, 0, reason: 'typed "$typed"');
      expect(readSavedPatterns(repository), patterns);
      final Matcher shownRefusal = typesBlank ? findsNothing : findsOneWidget;
      expect(
        findInSection(find.textContaining('is listed twice')),
        shownRefusal,
        reason: 'typed "$typed"',
      );
    }
  });

  testWidgets('test_remove_pattern_property_saves_the_list_without_it', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9944);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RemovedPattern removal = await _openAndRemoveRandomPattern(
        tester,
        random,
      );

      expect(readSavedPatterns(removal.repository), removal.others);
      expect(findInSection(find.text(removal.removed)), findsNothing);
    }
  });

  testWidgets('test_remove_then_add_property_keeps_every_other_pattern', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9946);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RemovedPattern removal = await _openAndRemoveRandomPattern(
        tester,
        random,
      );
      await addProtectedPattern(tester, removal.removed);

      expect(readSavedPatterns(removal.repository), <String>[
        ...removal.others,
        removal.removed,
      ]);
    }
  });

  testWidgets('test_protected_files_section_property_shows_the_refusal', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9947);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String refusal =
          'the pattern [$i is not valid: ${randomWordPhrase(random)}';
      final RefusingProtectedFilesRepository repository =
          RefusingProtectedFilesRepository(
            inner: buildServerGroupRepository(galleryAppServerGroup),
            refusal: refusal,
          );
      await pumpScrollableAtWidth(
        tester,
        width: desktopWidth,
        child: ProtectedFilesSection(workspaceRepository: repository),
      );

      final String typed = '[$i';
      await addProtectedPattern(tester, typed);

      expect(find.text(capitalizeFirstLetter(refusal)), findsOneWidget);
      expect(
        tester
            .widget<TextField>(findInSection(find.byType(TextField)))
            .controller
            ?.text,
        typed,
      );
      expect(tester.takeException(), isNull);
    }
  });
}
