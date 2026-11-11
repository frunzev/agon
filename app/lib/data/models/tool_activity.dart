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

final class ToolOutput extends ToolActivity {
  const ToolOutput({required super.callId, required this.text});

  final String text;
}
