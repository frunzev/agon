import 'package:agent_orchestration/features/tasks/run_task/file_patch_lines.dart';
import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/data/rules/document_line_diff.dart';

const String _lineBreak = '\n';

final class ShownFileChange {
  ShownFileChange({
    required this.path,
    required this.kind,
    required List<NumberedDiffLine> lines,
  }) : lines = List<NumberedDiffLine>.unmodifiable(lines);

  factory ShownFileChange.fromDiff(FileDiff diff) {
    return ShownFileChange(
      path: diff.path,
      kind: diff.kind,
      lines: readPatchLines(diff.patch),
    );
  }

  factory ShownFileChange.fromEdit(FileChange edit) {
    final bool isNewFile = edit.oldText.isEmpty;
    final List<DiffLine> lines = keepLinesAroundChanges(
      compareDocumentLines(edit.oldText, edit.newText),
    );
    return ShownFileChange(
      path: edit.path,
      kind: isNewFile ? FileDiffKind.created : FileDiffKind.updated,
      lines: <NumberedDiffLine>[
        for (int index = 0; index < lines.length; index += 1)
          (number: isNewFile ? index + 1 : null, line: lines[index]),
      ],
    );
  }

  final String path;
  final FileDiffKind kind;
  final List<NumberedDiffLine> lines;

  int get addedCount => _countLines(DiffLineChange.added);

  int get removedCount => _countLines(DiffLineChange.removed);

  String get writtenText {
    final List<String> writtenLines = <String>[
      for (final NumberedDiffLine numbered in lines)
        if (numbered.line.change != DiffLineChange.removed) numbered.line.text,
    ];
    return writtenLines.join(_lineBreak);
  }

  int _countLines(DiffLineChange change) {
    return lines
        .where((NumberedDiffLine numbered) => numbered.line.change == change)
        .length;
  }
}
