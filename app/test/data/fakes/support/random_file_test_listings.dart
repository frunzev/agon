import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/repository_files.dart';

import '../../../support/random_inputs.dart';
import 'repository_file_inputs.dart';

typedef ListedFileTestFolder = ({
  String folder,
  List<RepositoryEntry> entries,
});
typedef PickedFileTestFolder = ({
  FakeFileRepository repository,
  String folder,
});

List<FakeRepositoryFile> randomFileTestFiles(Random random) {
  return randomRepositoryFiles(random, address: fileTestAddress);
}

PickedFileTestFolder pickRandomFileTestFolder(Random random) {
  final List<FakeRepositoryFile> files = randomFileTestFiles(random);
  final FakeFileRepository repository = buildFileRepository(files);
  final String folder = pickOne(random, listEveryFileTestFolder(files));
  return (repository: repository, folder: folder);
}

Future<List<RepositoryEntry>> listFileTestRoot(
  List<FakeRepositoryFile> files,
) {
  return listFileTestFolder(buildFileRepository(files), '');
}

Future<List<ListedFileTestFolder>> listEveryFolderOf(
  List<FakeRepositoryFile> files,
) async {
  final FakeFileRepository repository = buildFileRepository(files);
  final List<ListedFileTestFolder> listedFolders = <ListedFileTestFolder>[];
  for (final String folder in listEveryFileTestFolder(files)) {
    final List<RepositoryEntry> entries = await listFileTestFolder(
      repository,
      folder,
    );
    listedFolders.add((folder: folder, entries: entries));
  }
  return listedFolders;
}

Future<List<RepositoryEntry>> listEveryEntryOf(
  List<FakeRepositoryFile> files,
) async {
  final List<RepositoryEntry> entries = <RepositoryEntry>[];
  for (final ListedFileTestFolder listed in await listEveryFolderOf(files)) {
    entries.addAll(listed.entries);
  }
  return entries;
}
