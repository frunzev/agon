import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/file_patch_lines.dart';
import 'package:agent_orchestration/features/tasks/run_task/shown_file_change.dart';
import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/rules/support/random_file_patches.dart';
import '../../../support/random_inputs.dart';

void main() {
  test('test_from_diff_property_keeps_the_file_and_counts_its_lines', () {
    final Random random = seededRandom(88011);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FilePatch written = randomFilePatch(random);
      final FileDiff diff = FileDiff(
        path: randomText(random),
        kind: pickOne(random, FileDiffKind.values),
        patch: written.patch,
      );

      final ShownFileChange change = ShownFileChange.fromDiff(diff);

      expect(change.path, diff.path);
      expect(change.kind, diff.kind);
      expect(change.lines, hasLength(written.lines.length));
      expect(
        change.addedCount,
        countLinesOf(written.lines, DiffLineChange.added),
      );
      expect(
        change.removedCount,
        countLinesOf(written.lines, DiffLineChange.removed),
      );
    }
  });

  test('test_written_text_property_holds_every_line_that_was_kept', () {
    final Random random = seededRandom(88012);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FilePatch written = randomFilePatch(random);
      final ShownFileChange change = ShownFileChange.fromDiff(
        FileDiff(
          path: randomText(random),
          kind: FileDiffKind.updated,
          patch: written.patch,
        ),
      );

      final StringBuffer keptText = StringBuffer();
      for (final NumberedDiffLine numbered in written.lines) {
        if (numbered.line.change != DiffLineChange.removed) {
          keptText.writeln(numbered.line.text);
        }
      }
      final bool keepsNoLine = keptText.isEmpty;
      final String shownText = change.writtenText;
      expect(keepsNoLine ? shownText : '$shownText\n', '$keptText');
    }
  });

  test('test_lines_property_cannot_be_changed_by_a_caller', () {
    final Random random = seededRandom(88013);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ShownFileChange change = ShownFileChange.fromDiff(
        randomFileDiff(random, path: randomText(random)),
      );

      expect(change.lines.clear, throwsUnsupportedError);
    }
  });
}
