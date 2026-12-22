import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/repository_files.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';

import '../../support/app_harness.dart';

final class CountingFileRepository implements FileRepository {
  CountingFileRepository(this._inner);

  final FileRepository _inner;
  final List<DeviceId?> askedPreferences = <DeviceId?>[];

  @override
  Future<RepositoryFileSource> openRepository({
    required ProjectId projectId,
    required String repositoryAddress,
    required DeviceId? preferredRunnerId,
  }) {
    askedPreferences.add(preferredRunnerId);
    return _inner.openRepository(
      projectId: projectId,
      repositoryAddress: repositoryAddress,
      preferredRunnerId: preferredRunnerId,
    );
  }

  @override
  Future<List<RepositoryEntry>> listFolder({
    required RepositoryBranchLocation location,
    required String folder,
  }) {
    return _inner.listFolder(location: location, folder: folder);
  }

  @override
  Future<RepositoryFile> readFile({
    required RepositoryBranchLocation location,
    required String path,
  }) {
    return _inner.readFile(location: location, path: path);
  }
}

AppDependencies withFileRepository(FileRepository fileRepository) {
  return replaceRepositories(
    buildGalleryDependencies(),
    fileRepository: fileRepository,
  );
}
