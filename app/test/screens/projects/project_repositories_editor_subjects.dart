import 'dart:math';

import 'package:agent_orchestration/data/models/project.dart';

import 'project_repositories_editor_inputs.dart';

typedef EditorWithDrafts = ({
  List<RepositoryDraft> drafts,
  EditorUnderTest subject,
});

EditorUnderTest buildRandomEditorWithoutPicker(Random random) {
  return buildEditorUnderTest(
    initialRepositories: randomInitialDrafts(random),
    folderPicker: null,
  );
}

EditorWithDrafts buildRandomEditorWithDrafts(Random random) {
  final List<RepositoryDraft> drafts = randomInitialDrafts(random);
  return (drafts: drafts, subject: _buildEditorWithoutPicker(drafts));
}

EditorWithDrafts buildEditorWithHostedDraft(Random random) {
  final List<RepositoryDraft> drafts = <RepositoryDraft>[
    ...randomInitialDrafts(random),
    RepositoryDraft(
      address: randomCanonicalHostedAddress(random),
      defaultBranch: 'main',
    ),
  ];
  return (drafts: drafts, subject: _buildEditorWithoutPicker(drafts));
}

void removeEveryDraft(EditorUnderTest subject, List<RepositoryDraft> drafts) {
  for (final RepositoryDraft draft in drafts) {
    subject.editor.removeRepository(draft.address);
  }
}

EditorUnderTest _buildEditorWithoutPicker(List<RepositoryDraft> drafts) {
  return buildEditorUnderTest(initialRepositories: drafts, folderPicker: null);
}
