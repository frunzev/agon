import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/file_patch_lines.dart';
import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:flutter_test/flutter_test.dart';

import 'line_patches.dart';
import 'random_inputs.dart';

const int _mostLines = 5000;

void main() {
  test('test_buildLinePatch_property_reads_back_as_the_replaced_line', () {
    final Random random = seededRandom(310051);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int number = 1 + random.nextInt(_mostLines);
      final String oldText = 'old ${random.nextInt(_mostLines)}';
      final String newText = 'new ${random.nextInt(_mostLines)}';

      final List<NumberedDiffLine> lines = readPatchLines(
        buildLinePatch(number: number, oldText: oldText, newText: newText),
      );
      final [NumberedDiffLine removed, NumberedDiffLine added] = lines;

      expect(removed.number, number);
      expect(removed.line.change, DiffLineChange.removed);
      expect(removed.line.text, oldText);
      expect(added.number, number);
      expect(added.line.change, DiffLineChange.added);
      expect(added.line.text, newText);
    }
  });
}
