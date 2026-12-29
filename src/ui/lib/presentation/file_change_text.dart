import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/data/rules/shown_file_change.dart';

String describeFileChange({
  required ShownFileChange change,
  required String shownPath,
}) {
  final String verb = switch (change.kind) {
    FileDiffKind.created => 'Created',
    FileDiffKind.updated => 'Updated',
    FileDiffKind.deleted => 'Deleted',
  };
  final String counts = <String>[
    if (change.addedCount > 0) '${change.addedCount} added',
    if (change.removedCount > 0) '${change.removedCount} removed',
  ].join(', ');
  if (counts.isEmpty || change.kind == FileDiffKind.deleted) {
    return '$verb $shownPath';
  }
  return '$verb $shownPath: $counts';
}
