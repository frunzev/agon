import 'dart:math';

import 'package:agent_orchestration/features/projects/hide_files/protected_files_section.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/tab_strip.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/form_finders.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/random_inputs.dart';
import '../../../support/server_group_repositories.dart';

const String _addLabel = 'Add';
const String removePatternLabel = 'Remove';
const String _tabLabel = 'Hidden files';
const List<String> _protectedPatternStems = <String>[
  '~/.config/secrets-',
  '*.pem.',
  '.env.',
  'keys/**/',
  '~/.aws/profile-',
];
const List<String> _blankPaddingTexts = <String>['', ' ', '   ', '\t', ' \n '];
const int _largestPatternCount = 5;

List<String> randomPatterns(Random random, {required int least}) {
  final int patternCount = least + random.nextInt(_largestPatternCount);
  return <String>[
    for (int i = 0; i < patternCount; i += 1)
      '${pickOne(random, _protectedPatternStems)}$i',
  ];
}

String randomPadding(Random random) => pickOne(random, _blankPaddingTexts);

Finder findInSection(Finder matching) {
  return find.descendant(
    of: find.byType(ProtectedFilesSection),
    matching: matching,
  );
}

Future<FakeWorkspaceRepository> openProtectedFilesSettings(
  WidgetTester tester, {
  required List<String> patterns,
}) async {
  final FakeWorkspaceRepository repository = buildServerGroupRepository(
    galleryAppServerGroup,
  );
  await repository.saveProtectedFiles(
    workspaceId: GalleryWorkspaceIds.acme,
    patterns: patterns,
  );
  final AppDependencies dependencies = replaceRepositories(
    buildGalleryDependencies(),
    workspaceRepository: repository,
  );

  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: const SectionRoute(AppSection.settings),
    dependencies: dependencies,
  );
  await tapVisible(
    tester,
    find.descendant(of: find.byType(TabStrip), matching: find.text(_tabLabel)),
  );
  await pumpFrames(tester);
  return repository;
}

List<String> readSavedPatterns(FakeWorkspaceRepository repository) {
  return repository.currentWorkspace().protectedFiles;
}

Future<void> addProtectedPattern(WidgetTester tester, String typedText) async {
  final Finder field = findInSection(find.byType(TextField));
  await tester.ensureVisible(field);
  await tester.enterText(field, typedText);
  await pumpFrames(tester);
  await tapVisible(tester, findInSection(find.text(_addLabel)));
  await pumpFrames(tester);
}

Future<void> removeProtectedPattern(WidgetTester tester, int index) async {
  await tapVisible(
    tester,
    findInSection(find.byTooltip(removePatternLabel)).at(index),
  );
  await pumpFrames(tester);
}
