import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/repository_files.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';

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
