import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/file_change_text.dart';
import 'package:agent_orchestration/features/tasks/run_task/shown_file_change.dart';
import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/data/rules/document_line_diff.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/models/support/random_tool_activities.dart'
    show randomFileChange;
import '../../../support/random_inputs.dart';

void main() {
  test(
    'test_shown_file_change_property_counts_match_the_whole_difference',
    () {
      final Random random = seededRandom(1142001);
      for (int i = 0; i < propertyIterations; i += 1) {
        final FileChange edit = randomFileChange(random);
        final Map<DiffLineChange, int> counts = <DiffLineChange, int>{};
        for (final DiffLine line in compareDocumentLines(
          edit.oldText,
          edit.newText,
        )) {
          counts[line.change] = (counts[line.change] ?? 0) + 1;
        }

        final ShownFileChange change = ShownFileChange.fromEdit(edit);

        expect(change.addedCount, counts[DiffLineChange.added] ?? 0);
        expect(change.removedCount, counts[DiffLineChange.removed] ?? 0);
      }
    },
  );

  test('test_describe_file_change_property_names_the_file_and_counts', () {
    final Random random = seededRandom(1142002);
    for (int i = 0; i < propertyIterations; i += 1) {
      final FileChange edit = randomFileChange(random);
      final FileDiffKind kind = pickOne(random, FileDiffKind.values);
      final ShownFileChange change = ShownFileChange(
        path: edit.path,
        kind: kind,
        lines: ShownFileChange.fromEdit(edit).lines,
      );

      final String description = describeFileChange(
        change: change,
        shownPath: edit.path,
      );

      final String verb = switch (kind) {
        FileDiffKind.created => 'Created',
        FileDiffKind.updated => 'Updated',
        FileDiffKind.deleted => 'Deleted',
      };
      final String named = '$verb ${edit.path}';
      expect(description, startsWith(named));
      final String counts = description.substring(named.length);
      if (kind == FileDiffKind.deleted) {
        expect(counts, isEmpty);
        continue;
      }
      expect(
        counts.contains('${change.addedCount} added'),
        change.addedCount > 0,
      );
      expect(
        counts.contains('${change.removedCount} removed'),
        change.removedCount > 0,
      );
    }
  });

  test('test_keep_lines_around_changes_property_keeps_only_near_lines', () {
    final Random random = seededRandom(1142003);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<DiffLine> lines = <DiffLine>[
        for (int index = 0; index < random.nextInt(60); index += 1)
          DiffLine(
            change: random.nextInt(12) == 0
                ? pickOne(random, DiffLineChange.values)
                : DiffLineChange.unchanged,
            text: 'line $index',
          ),
      ];
      final List<int> changedPositions = <int>[
        for (int index = 0; index < lines.length; index += 1)
          if (lines[index].change != DiffLineChange.unchanged) index,
      ];

      final List<DiffLine> kept = keepLinesAroundChanges(lines);

      final List<DiffLine> expected = <DiffLine>[
        for (int index = 0; index < lines.length; index += 1)
          if (changedPositions.any(
            (int changed) => (changed - index).abs() <= shownLinesAroundChange,
          ))
            lines[index],
      ];
      expect(kept, expected);
    }
  });
}
