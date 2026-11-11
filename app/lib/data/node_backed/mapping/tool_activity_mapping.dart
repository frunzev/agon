import 'package:agent_orchestration/bridge/codecs/tool_activity_values.dart'
    as node;
import 'package:agent_orchestration/data/models/tool_activity.dart';

FileChange _mapFileChangeFromNode(node.FileChange change) {
  return FileChange(
    path: change.path,
    oldText: change.oldText,
    newText: change.newText,
  );
}

ToolActivity? mapToolActivityFromNode(node.ToolActivity? activity) {
  switch (activity) {
    case null:
      return null;
    case node.ToolCall():
      return ToolCall(
        callId: activity.callId,
        toolName: activity.toolName,
        input: activity.input,
        fileChanges: <FileChange>[
          for (final node.FileChange change in activity.fileChanges)
            _mapFileChangeFromNode(change),
        ],
      );
    case node.ToolOutput():
      return ToolOutput(callId: activity.callId, text: activity.text);
  }
}
