import 'package:agent_orchestration/data/models/tool_activity.dart';

bool _isSameFileChange(FileChange first, FileChange second) {
  return first.path == second.path &&
      first.oldText == second.oldText &&
      first.newText == second.newText;
}

bool _haveSameFileChanges(List<FileChange> first, List<FileChange> second) {
  if (first.length != second.length) {
    return false;
  }
  for (int index = 0; index < first.length; index += 1) {
    if (!_isSameFileChange(first[index], second[index])) {
      return false;
    }
  }
  return true;
}

bool _isSameToolCall(ToolCall first, ToolCall second) {
  return first.callId == second.callId &&
      first.toolName == second.toolName &&
      first.input == second.input &&
      _haveSameFileChanges(first.fileChanges, second.fileChanges);
}

bool isSameToolActivity(ToolActivity? first, ToolActivity? second) {
  if (first is ToolCall && second is ToolCall) {
    return _isSameToolCall(first, second);
  }
  if (first is ToolOutput && second is ToolOutput) {
    return first.callId == second.callId && first.text == second.text;
  }
  return first == null && second == null;
}
