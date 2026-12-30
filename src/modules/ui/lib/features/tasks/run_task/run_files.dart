import 'package:agent_orchestration/features/tasks/run_task/shown_file_change.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';

const String openFileToolName = 'open_file';
const String _pathSeparator = '/';

final class ChangedFile {
  ChangedFile({required this.path, required List<ShownFileChange> changes})
    : changes = List<ShownFileChange>.unmodifiable(changes);

  final String path;
  final List<ShownFileChange> changes;

  int get addedCount {
    return changes.fold(
      0,
      (int count, ShownFileChange change) => count + change.addedCount,
    );
  }

  int get removedCount {
    return changes.fold(
      0,
      (int count, ShownFileChange change) => count + change.removedCount,
    );
  }
}

final class OpenedFile {
  const OpenedFile({required this.path, required this.openedAt});

  final String path;
  final DateTime openedAt;
}

List<ChangedFile> listChangedFiles(Run run) {
  final Map<String, List<ShownFileChange>> changesByPath =
      <String, List<ShownFileChange>>{};
  for (final FileDiff diff in _listFileDiffs(run)) {
    changesByPath
        .putIfAbsent(diff.path, () => <ShownFileChange>[])
        .add(ShownFileChange.fromDiff(diff));
  }
  return <ChangedFile>[
    for (final MapEntry<String, List<ShownFileChange>> changed
        in changesByPath.entries)
      ChangedFile(path: changed.key, changes: changed.value),
  ];
}

OpenedFile? findLatestOpenedFile(Run run) {
  for (final LogLine line in run.log.reversed) {
    final ToolActivity? activity = line.toolActivity;
    if (activity is ToolCall && activity.toolName == openFileToolName) {
      return OpenedFile(path: activity.input, openedAt: line.at);
    }
  }
  return null;
}

String shortenTaskPath({required Run run, required String path}) {
  final Set<String> repositoryFolders = <String>{
    readRepositoryFolder(path),
    for (final FileDiff diff in _listFileDiffs(run))
      readRepositoryFolder(diff.path),
  };
  if (repositoryFolders.length > 1) {
    return path;
  }
  return readPathInRepository(path);
}

String readRepositoryFolder(String taskPath) {
  return taskPath.split(_pathSeparator).first;
}

String readPathInRepository(String taskPath) {
  return taskPath.split(_pathSeparator).skip(1).join(_pathSeparator);
}

List<FileDiff> _listFileDiffs(Run run) {
  final List<FileDiff> diffs = <FileDiff>[];
  for (final LogLine line in run.log) {
    final ToolActivity? activity = line.toolActivity;
    if (activity is ToolOutput) {
      diffs.addAll(activity.fileDiffs);
    }
  }
  return diffs;
}
