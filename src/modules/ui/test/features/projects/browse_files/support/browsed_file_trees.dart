import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/file_tree_controller.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../file_property_inputs.dart';
import '../file_tree_view_inputs.dart';

typedef PumpedFileTree = ({FolderTree tree, FileTreeController controller});

typedef BrowsedFileTree = ({
  FolderTree tree,
  FileTreeController controller,
  Set<String> openFolders,
});

typedef RefusedFolderTree = ({
  FolderTree tree,
  FileTreeController controller,
  String folder,
});

typedef BrowsedTreeLines = ({
  FileTreeController controller,
  List<VisibleTreeLine> modelLines,
  List<ShownTreeRow> shownRows,
});

typedef FileOpeningTree = ({
  FileTreeController controller,
  List<String> openedFiles,
});

Future<FileTreeController> pumpFileTreeOfFolders(
  WidgetTester tester,
  Random random, {
  required FolderTree tree,
}) {
  return pumpRevealedFileTree(
    tester,
    random,
    repository: ScriptedFolderRepository(folders: tree),
    currentPath: null,
    onOpenFile: ignoreOpenedFile,
  );
}

Future<PumpedFileTree> pumpRandomFileTree(
  WidgetTester tester,
  Random random,
) async {
  final FolderTree tree = randomFolderTree(random);
  final FileTreeController controller = await pumpFileTreeOfFolders(
    tester,
    random,
    tree: tree,
  );
  return (tree: tree, controller: controller);
}

Future<BrowsedFileTree> pumpRandomlyBrowsedFileTree(
  WidgetTester tester,
  Random random,
) async {
  final PumpedFileTree pumped = await pumpRandomFileTree(tester, random);
  final Set<String> openFolders = await openRandomFolders(tester, random);
  return (
    tree: pumped.tree,
    controller: pumped.controller,
    openFolders: openFolders,
  );
}

Future<BrowsedTreeLines> pumpRandomlyBrowsedTreeLines(
  WidgetTester tester,
  Random random,
) async {
  final BrowsedFileTree browsed = await pumpRandomlyBrowsedFileTree(
    tester,
    random,
  );
  final List<VisibleTreeLine> modelLines = listVisibleLinesByModel(
    browsed.tree,
    browsed.openFolders,
  );
  final List<ShownTreeRow> shownRows = readShownTreeRows(tester);
  return (
    controller: browsed.controller,
    modelLines: modelLines,
    shownRows: shownRows,
  );
}

Future<FileOpeningTree> pumpRandomFileOpeningTree(
  WidgetTester tester,
  Random random,
) async {
  final List<String> openedFiles = <String>[];
  final FileTreeController controller = await pumpRevealedFileTree(
    tester,
    random,
    repository: ScriptedFolderRepository(folders: randomFolderTree(random)),
    currentPath: null,
    onOpenFile: openedFiles.add,
  );
  return (controller: controller, openedFiles: openedFiles);
}

Future<RefusedFolderTree?> pumpTreeAfterTappingRefusedFolder(
  WidgetTester tester,
  Random random,
) async {
  final FolderTree tree = randomFolderTree(random);
  final List<String> folders = listVisibleFolderPaths(tree, <String>{});
  if (folders.isEmpty) {
    return null;
  }
  final ScriptedFolderRepository repository = ScriptedFolderRepository(
    folders: tree,
  );
  final FileTreeController controller = await pumpRevealedFileTree(
    tester,
    random,
    repository: repository,
    currentPath: null,
    onOpenFile: ignoreOpenedFile,
  );
  final String folder = pickOne(random, folders);
  repository.refusedFolders.add(folder);

  await tapTreeRow(tester, folder);

  return (tree: tree, controller: controller, folder: folder);
}
