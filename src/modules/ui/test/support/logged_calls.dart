import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';

import 'gallery/gallery_moments.dart';

LogLine logCall({required String stepName, required String text}) {
  return LogLine(
    at: galleryNow,
    stepName: stepName,
    text: text,
    isError: false,
    toolActivity: ToolCall(
      callId: text,
      toolName: 'Bash',
      input: text,
      fileChanges: const <FileChange>[],
    ),
  );
}
