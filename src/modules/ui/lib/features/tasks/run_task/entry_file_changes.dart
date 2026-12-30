import 'package:agent_orchestration/features/tasks/run_task/shown_file_change.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';

typedef EntryFileChange = ({ShownFileChange change, String? taskPath});

List<EntryFileChange> listFileChanges(StepConversationEntry entry) {
  return switch (entry) {
    LoneToolOutputEntry() => _describeDiffs(entry.answer.output),
    ToolCallEntry() => _describeCall(entry),
    _ => const <EntryFileChange>[],
  };
}

List<EntryFileChange> _describeCall(ToolCallEntry entry) {
  final ToolAnswer? answer = entry.answer;
  if (answer != null && answer.output.fileDiffs.isNotEmpty) {
    return _describeDiffs(answer.output);
  }
  return <EntryFileChange>[
    for (final FileChange edit in entry.call.fileChanges)
      (change: ShownFileChange.fromEdit(edit), taskPath: null),
  ];
}

List<EntryFileChange> _describeDiffs(ToolOutput output) {
  return <EntryFileChange>[
    for (final FileDiff diff in output.fileDiffs)
      (change: ShownFileChange.fromDiff(diff), taskPath: diff.path),
  ];
}
