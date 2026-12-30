import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/repository_file_paths.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';

import '../../../../support/random_inputs.dart';
import '../file_property_inputs.dart';

const String _pathSeparator = '/';
const int _mostChanges = 4;

void changeFolderTreeRandomly(Random random, FolderTree tree) {
  final int changeCount = 1 + random.nextInt(_mostChanges);

  for (int i = 0; i < changeCount; i += 1) {
    final String folder = pickOne(random, tree.keys.toList());
    final String name = _pickHeldOrNewName(random, tree[folder]!);
    _removeEntry(tree, folder, name);

    switch (random.nextInt(3)) {
      case 0:
        _addEntry(tree, folder, name, RepositoryEntryKind.file);
      case 1:
        _addEntry(tree, folder, name, RepositoryEntryKind.folder);
        _fillNewFolder(random, tree, joinRepositoryPath(folder, name));
    }
  }
}

String _pickHeldOrNewName(Random random, List<RepositoryEntry> entries) {
  if (entries.isEmpty || random.nextBool()) {
    return randomHostileFileStem(random);
  }
  return pickOne(random, entries).name;
}

void _removeEntry(FolderTree tree, String folder, String name) {
  tree[folder] = <RepositoryEntry>[
    for (final RepositoryEntry entry in tree[folder]!)
      if (entry.name != name) entry,
  ];

  final String path = joinRepositoryPath(folder, name);
  tree.removeWhere(
    (String heldFolder, List<RepositoryEntry> _) =>
        heldFolder == path || heldFolder.startsWith('$path$_pathSeparator'),
  );
}

void _addEntry(
  FolderTree tree,
  String folder,
  String name,
  RepositoryEntryKind kind,
) {
  tree[folder] = <RepositoryEntry>[
    ...tree[folder]!,
    RepositoryEntry(name: name, kind: kind, size: null),
  ];
}

void _fillNewFolder(Random random, FolderTree tree, String newFolder) {
  final FolderTree content = randomFolderTree(random);
  for (final String innerFolder in content.keys) {
    final String path = innerFolder == repositoryRootFolder
        ? newFolder
        : joinRepositoryPath(newFolder, innerFolder);
    tree[path] = content[innerFolder]!;
  }
}
