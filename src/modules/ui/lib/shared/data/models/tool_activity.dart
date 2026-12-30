import 'package:agent_orchestration/shared/data/models/wire_named.dart';

sealed class ToolActivity {
  const ToolActivity({required this.callId});

  final String callId;
}

final class FileChange {
  const FileChange({
    required this.path,
    required this.oldText,
    required this.newText,
  });

  final String path;
  final String oldText;
  final String newText;
}

final class ToolCall extends ToolActivity {
  ToolCall({
    required super.callId,
    required this.toolName,
    required this.input,
    required List<FileChange> fileChanges,
  }) : fileChanges = List<FileChange>.unmodifiable(fileChanges);

  final String toolName;
  final String input;
  final List<FileChange> fileChanges;
}

enum FileDiffKind implements WireNamed {
  created('created'),
  updated('updated'),
  deleted('deleted');

  FileDiffKind(this.wireName);

  @override
  final String wireName;

  static FileDiffKind decode(Object? json) => decodeWireName(values, json);
}

final class FileDiff {
  const FileDiff({
    required this.path,
    required this.kind,
    required this.patch,
  });

  final String path;
  final FileDiffKind kind;
  final String patch;
}

final class ToolOutput extends ToolActivity {
  const ToolOutput({
    required super.callId,
    required this.text,
    this.fileDiffs = const <FileDiff>[],
  });

  final String text;
  final List<FileDiff> fileDiffs;
}
