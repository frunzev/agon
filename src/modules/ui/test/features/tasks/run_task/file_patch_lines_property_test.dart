import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/file_patch_lines.dart';
import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/rules/support/random_file_patches.dart';
import '../../../support/random_inputs.dart';

void main() {
  test('test_read_patch_lines_property_reads_back_every_written_line', () {
    final Random random = seededRandom(88001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FilePatch written = randomFilePatch(random);

      final List<NumberedDiffLine> lines = readPatchLines(written.patch);

      expect(
        lines.map(describeNumberedLine).toList(),
        written.lines.map(describeNumberedLine).toList(),
      );
    }
  });

  test('test_read_patch_lines_property_numbers_rise_on_each_side', () {
    final Random random = seededRandom(88002);

    for (int i = 0; i < propertyIterations; i += 1) {
      int lastRemoved = 0;
      int lastWritten = 0;

      for (final NumberedDiffLine numbered in readPatchLines(
        randomFilePatch(random).patch,
      )) {
        final int number = numbered.number!;
        if (numbered.line.change == DiffLineChange.removed) {
          expect(number, greaterThan(lastRemoved));
          lastRemoved = number;
        } else {
          expect(number, greaterThan(lastWritten));
          lastWritten = number;
        }
      }
    }
  });
}
