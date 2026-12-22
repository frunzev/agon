import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/folder_picker.dart';
import 'package:agent_orchestration/data/models/project.dart';

import '../../../support/fixed_folder_picker.dart';
import '../../../support/random_inputs.dart';
import '../project_screen_inputs.dart';
import '../repository_dialog_steps.dart';

typedef DialogOverRepositories = ({
  AddRepositoryDialogPage page,
  List<Repository> repositories,
});

typedef DialogOverRepositoriesCheck = Future<void> Function(
  WidgetTester tester,
  Random random,
  DialogOverRepositories dialog,
);

FolderPicker? _randomPicker(Random random) {
  return random.nextBool() ? FixedFolderPicker(null) : null;
}

Future<AddRepositoryDialogPage> openDialogOverRepositories(
  WidgetTester tester,
  Random random,
  List<Repository> repositories,
) async {
  await tester.pumpWidget(const SizedBox.shrink());
  return await openAddRepositoryDialog(
    tester,
    random: random,
    stored: buildStoredProject(random, repositories),
    folderPicker: _randomPicker(random),
  );
}

List<Repository> _listHostedRepositories(Random random) {
  final List<Repository> repositories = <Repository>[];
  for (final Repository repository in randomScreenRepositories(random)) {
    if (!repository.address.startsWith('local:')) {
      repositories.add(repository);
    }
  }
  return repositories;
}

Future<void> _openDialogAndCheck(
  WidgetTester tester,
  Random random,
  List<Repository> repositories,
  DialogOverRepositoriesCheck check,
) async {
  final AddRepositoryDialogPage page = await openDialogOverRepositories(
    tester,
    random,
    repositories,
  );

  await check(tester, random, (page: page, repositories: repositories));
}

Future<void> checkEachDialogOverRandomRepositories(
  WidgetTester tester,
  Random random,
  DialogOverRepositoriesCheck check,
) async {
  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final List<Repository> repositories = randomScreenRepositories(random);

    await _openDialogAndCheck(tester, random, repositories, check);
  }
}

Future<void> checkEachDialogOverHostedRepositories(
  WidgetTester tester,
  Random random,
  DialogOverRepositoriesCheck check,
) async {
  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final List<Repository> repositories = _listHostedRepositories(random);
    if (repositories.isEmpty) {
      continue;
    }

    await _openDialogAndCheck(tester, random, repositories, check);
  }
}
