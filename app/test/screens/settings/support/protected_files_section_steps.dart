import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

import 'protected_files_section_harness.dart';

Future<FakeWorkspaceRepository> pumpSectionWithPatterns(
  WidgetTester tester, {
  required Random random,
  required List<String> patterns,
}) async {
  final FakeWorkspaceRepository repository = await buildRepositoryWithPatterns(
    patterns,
  );
  await pumpProtectedFiles(
    tester,
    width: randomSectionWidth(random),
    repository: repository,
  );
  return repository;
}

Future<HeldProtectedFilesRepository> pumpHeldSectionWithPatterns(
  WidgetTester tester, {
  required Random random,
  required List<String> patterns,
}) async {
  final HeldProtectedFilesRepository repository = HeldProtectedFilesRepository(
    inner: await buildRepositoryWithPatterns(patterns),
  );
  await pumpProtectedFiles(
    tester,
    width: randomSectionWidth(random),
    repository: repository,
  );
  return repository;
}

Future<void> pumpFailingSection(
  WidgetTester tester, {
  required Random random,
  required FakeWorkspaceRepository inner,
  required Object failure,
}) async {
  await pumpProtectedFiles(
    tester,
    width: randomSectionWidth(random),
    repository: FailingProtectedFilesRepository(
      inner: inner,
      failure: failure,
    ),
  );
}

List<VoidCallback?> readSectionButtonActions(WidgetTester tester) {
  final Iterable<AppButton> buttons = tester.widgetList<AppButton>(
    findInProtectedFiles(find.byType(AppButton)),
  );
  return <VoidCallback?>[
    for (final AppButton button in buttons) button.onPressed,
  ];
}

List<String> readShownPatterns(List<String> candidates) {
  return <String>[
    for (final String pattern in candidates)
      if (find.text(pattern).evaluate().isNotEmpty) pattern,
  ];
}
