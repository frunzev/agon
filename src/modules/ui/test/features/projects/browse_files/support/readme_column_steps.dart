import 'package:agent_orchestration/features/projects/browse_files/file_tree_controller.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../files_screen_pumps.dart';
import '../files_screen_repositories.dart';
import '../readme_column_inputs.dart';

Future<void> pumpReadmeColumnAndRevealRoot(
  WidgetTester tester,
  FileTreeController tree,
) async {
  await pumpReadmeColumn(tester, tree);
  await revealRootFolder(tester, tree);
}

Future<void> releaseHeldAnswersAfterClosing(
  WidgetTester tester,
  ScreenFileRepository files,
) async {
  await tester.pumpWidget(const SizedBox.shrink());
  files.releaseHeldAnswers();
  await settleFilesScreen(tester);
}

Future<void> releaseHeldAnswersAfterSwapping(
  WidgetTester tester, {
  required ScreenFileRepository heldFiles,
  required FileTreeController nextTree,
}) async {
  await pumpReadmeColumn(tester, nextTree);
  heldFiles.releaseHeldAnswers();
  await settleFilesScreen(tester);
}
