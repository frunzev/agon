import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter_test/flutter_test.dart';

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
