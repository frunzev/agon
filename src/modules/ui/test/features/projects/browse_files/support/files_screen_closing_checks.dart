import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/file_tree_controller.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_tree_view.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../files_screen_pumps.dart';
import 'unsettled_files_screen_pumps.dart';

const int _largestClosingDelay = 6;

void _ignoreChange() {}

Future<void> expectClosingAtRandomMomentIsQuiet(
  WidgetTester tester, {
  required Random random,
  required Widget screen,
}) async {
  await pumpFilesScreenUnsettled(
    tester,
    size: randomScreenSize(random),
    screen: screen,
  );
  final int delay = random.nextInt(_largestClosingDelay);
  for (int pump = 0; pump < delay; pump += 1) {
    await tester.pump();
  }
  await closeFilesScreen(tester);

  expect(tester.takeException(), isNull);
}

Future<void> expectClosingReleasesTheTree(WidgetTester tester) async {
  final FileTreeController tree = tester
      .widget<FileTreeView>(find.byType(FileTreeView))
      .controller;
  await closeFilesScreen(tester);

  expect(() => tree.addListener(_ignoreChange), throwsFlutterError);
}
