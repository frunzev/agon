import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';

Future<void> expectProtectedFilesOfMissingWorkspaceRefused(
  WorkspaceRepository repository, {
  required WorkspaceId missing,
  required List<String> patterns,
}) async {
  await expectLater(
    repository.saveProtectedFiles(workspaceId: missing, patterns: patterns),
    throwsA(isA<RecordNotFound>()),
  );
  await expectLater(
    repository.resetProtectedFiles(missing),
    throwsA(isA<RecordNotFound>()),
  );
}
