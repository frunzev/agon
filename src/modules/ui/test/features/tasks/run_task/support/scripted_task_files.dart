import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/data/repository/file_repository.dart';

import '../../../../support/gallery/gallery_identifiers.dart';

const String shownTaskBranch = 'fix-login';
final FilesFromRunner taskFilesOfRunner = FilesFromRunner(
  runnerId: GalleryDeviceIds.officeServer,
  runnerName: 'office-server',
  branches: const <String>['main'],
  taskBranches: const <String>[shownTaskBranch],
);

final class ScriptedTaskFiles implements FileRepository {
  ScriptedTaskFiles(this.readAnswer);

  final Future<RepositoryFile> Function() readAnswer;

  @override
  Future<RepositoryFileSource> openRepository({
    required ProjectId projectId,
    required String repositoryAddress,
    required DeviceId? preferredRunnerId,
  }) async {
    return taskFilesOfRunner;
  }

  @override
  Future<RepositoryFile> readFile({
    required RepositoryBranchLocation location,
    required String path,
  }) {
    return readAnswer();
  }

  @override
  Object? noSuchMethod(Invocation invocation) {
    throw StateError('only one file was asked for');
  }
}
