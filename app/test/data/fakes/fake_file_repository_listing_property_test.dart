import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/repository_files.dart';

import '../../support/random_inputs.dart';
import 'support/random_file_test_listings.dart';
import 'support/repository_file_inputs.dart';

int _compareLikeTheNode(ListedEntryView first, ListedEntryView second) {
  final int firstRank = first.kind == RepositoryEntryKind.folder ? 0 : 1;
  final int secondRank = second.kind == RepositoryEntryKind.folder ? 0 : 1;
  if (firstRank != secondRank) {
    return firstRank - secondRank;
  }
  final int ignoringCase = compareFileTestCodePoints(
    first.name.toLowerCase(),
    second.name.toLowerCase(),
  );
  if (ignoringCase != 0) {
    return ignoringCase;
  }
  return compareFileTestCodePoints(first.name, second.name);
}

List<ListedEntryView> _modelListing(
  List<FakeRepositoryFile> files,
  String folder,
) {
  final String prefix = folder.isEmpty ? '' : '$folder$fileTestSeparator';
  final Map<String, ListedEntryView> byName = <String, ListedEntryView>{};
  for (final FakeRepositoryFile file in files) {
    if (!file.path.startsWith(prefix)) {
      continue;
    }
    final List<String> rest = file.path
        .substring(prefix.length)
        .split(fileTestSeparator);
    final bool isDirect = rest.length == 1;
    byName[rest.first] = (
      name: rest.first,
      kind: isDirect ? RepositoryEntryKind.file : RepositoryEntryKind.folder,
      size: isDirect ? file.size : null,
    );
  }
  final List<ListedEntryView> ordered = byName.values.toList();
  ordered.sort(_compareLikeTheNode);
  return ordered;
}

void main() {
  test('test_list_folder_property_matches_a_reference_model', () async {
    final Random random = seededRandom(64701);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<FakeRepositoryFile> files = randomFileTestFiles(random);

      for (final ListedFileTestFolder listed in await listEveryFolderOf(
        files,
      )) {
        expect(
          describeListedEntries(listed.entries),
          orderedEquals(_modelListing(files, listed.folder)),
          reason: listed.folder,
        );
      }
    }
  });

  test('test_list_folder_property_normalizes_the_folder_like_the_'
      'node', () async {
    final Random random = seededRandom(64702);

    for (int i = 0; i < propertyIterations; i += 1) {
      final (:FakeFileRepository repository, :String folder) =
          pickRandomFileTestFolder(random);
      final String typed = pickOne(random, <String>[
        './$folder',
        './/$folder/.',
        folder.replaceAll(fileTestSeparator, '//'),
        folder.replaceAll(fileTestSeparator, '/./'),
      ]);

      final List<RepositoryEntry> plain = await listFileTestFolder(
        repository,
        folder,
      );
      final List<RepositoryEntry> noisy = await listFileTestFolder(
        repository,
        typed,
      );

      expect(
        describeListedEntries(noisy),
        orderedEquals(describeListedEntries(plain)),
      );
    }
  });

  test('test_list_folder_property_missing_or_leaving_folders_are_'
      'refused', () async {
    final Random random = seededRandom(64703);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<FakeRepositoryFile> files = randomFileTestFiles(random);
      final FakeFileRepository repository = buildFileRepository(files);
      final FakeRepositoryFile file = pickOne(random, files);
      final String refused = pickOne(random, <String>[
        file.path,
        '${file.path}/deeper',
        'missing-${randomText(random)}',
        '/${findParentFolder(file.path)}',
        '../${findParentFolder(file.path)}',
        r'src\auth',
      ]);

      await expectLater(
        listFileTestFolder(repository, refused),
        throwsStateError,
        reason: refused,
      );
    }
  });

  test('test_describe_file_property_file_entries_carry_their_size', () async {
    final Random random = seededRandom(64704);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<FakeRepositoryFile> files = randomFileTestFiles(random);
      final FakeRepositoryFile file = pickOne(random, files);

      final List<RepositoryEntry> listed = await listFileTestFolder(
        buildFileRepository(files),
        findParentFolder(file.path),
      );

      final RepositoryEntry entry = listed.singleWhere(
        (RepositoryEntry entry) => entry.name == findLastPart(file.path),
      );
      expect(entry.kind, RepositoryEntryKind.file);
      expect(entry.size, file.size);
    }
  });

  test('test_describe_file_property_every_file_is_listed_exactly_'
      'once', () async {
    final Random random = seededRandom(64705);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<FakeRepositoryFile> files = randomFileTestFiles(random);
      int fileEntryCount = 0;

      for (final ListedFileTestFolder listed in await listEveryFolderOf(
        files,
      )) {
        fileEntryCount += listed.entries
            .where((RepositoryEntry e) => e.kind == RepositoryEntryKind.file)
            .length;
      }

      expect(fileEntryCount, files.length);
    }
  });

  test('test_describe_file_property_names_never_hold_a_separator', () async {
    final Random random = seededRandom(64706);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<RepositoryEntry> entries = await listEveryEntryOf(
        randomFileTestFiles(random),
      );

      for (final RepositoryEntry entry in entries) {
        expect(entry.name, isNot(contains(fileTestSeparator)));
        expect(entry.name, isNotEmpty);
      }
    }
  });

  test('test_list_folder_property_is_unmodifiable', () async {
    final Random random = seededRandom(64712);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<RepositoryEntry> root = await listFileTestRoot(
        randomFileTestFiles(random),
      );

      expect(() => root.add(root.first), throwsUnsupportedError);
    }
  });
}
