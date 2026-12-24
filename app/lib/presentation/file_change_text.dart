import 'package:agent_orchestration/data/models/diff_line.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';

int countChangedLines(List<DiffLine> lines, DiffLineChange change) {
  return lines.where((DiffLine line) => line.change == change).length;
}

String describeFileChange({
  required FileChange change,
  required List<DiffLine> lines,
}) {
  final int addedCount = countChangedLines(lines, DiffLineChange.added);
  final int removedCount = countChangedLines(lines, DiffLineChange.removed);
  final String verb = change.oldText.isEmpty ? 'Created' : 'Updated';
  final String counts = <String>[
    if (addedCount > 0) '$addedCount added',
    if (removedCount > 0) '$removedCount removed',
  ].join(', ');
  if (counts.isEmpty) {
    return '$verb ${change.path}';
  }
  return '$verb ${change.path}: $counts';
}
