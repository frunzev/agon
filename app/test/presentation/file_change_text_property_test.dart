import 'dart:math';

import 'package:agent_orchestration/data/models/diff_line.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/data/rules/document_line_diff.dart';
import 'package:agent_orchestration/presentation/file_change_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../data/models/support/random_tool_activities.dart'
    show randomFileChange;
import '../support/random_inputs.dart';

void main() {
  test('test_count_changed_lines_property_kinds_add_up_to_all_lines', () {
    final Random random = seededRandom(1142001);
    for (int i = 0; i < propertyIterations; i += 1) {
      final FileChange change = randomFileChange(random);
      final List<DiffLine> lines = compareDocumentLines(
        change.oldText,
        change.newText,
      );

      int total = 0;
      for (final DiffLineChange kind in DiffLineChange.values) {
        total += countChangedLines(lines, kind);
      }

      expect(total, lines.length);
    }
  });

  test('test_describe_file_change_property_names_the_file_and_counts', () {
    final Random random = seededRandom(1142002);
    for (int i = 0; i < propertyIterations; i += 1) {
      final FileChange change = randomFileChange(random);
      final List<DiffLine> lines = compareDocumentLines(
        change.oldText,
        change.newText,
      );
      final int addedCount = countChangedLines(lines, DiffLineChange.added);
      final int removedCount = countChangedLines(
        lines,
        DiffLineChange.removed,
      );

      final String description = describeFileChange(
        change: change,
        lines: lines,
      );

      final String verb = change.oldText.isEmpty ? 'Created' : 'Updated';
      expect(description, startsWith('$verb ${change.path}'));
      final String counts = description.substring(
        '$verb ${change.path}'.length,
      );
      expect(counts.contains('$addedCount added'), addedCount > 0);
      expect(counts.contains('$removedCount removed'), removedCount > 0);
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
