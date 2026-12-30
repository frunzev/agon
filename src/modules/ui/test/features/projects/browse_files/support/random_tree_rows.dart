import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/file_tree_view.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../file_tree_row_inputs.dart';

typedef PumpedTreeRow = ({FileTreeRow row, double width});

Future<PumpedTreeRow> pumpRandomTreeRow(
  WidgetTester tester,
  Random random,
) async {
  final FileTreeRow row = randomFileTreeRow(
    random,
    folderState: pickOne(random, FolderState.values),
    onTap: ignoreTreeRowTap,
  );
  final double width = await pumpFileTreeRows(tester, random, <FileTreeRow>[
    row,
  ]);
  return (row: row, width: width);
}
