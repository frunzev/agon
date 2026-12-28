import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/data/rules/run_files.dart';
import 'package:agent_orchestration/presentation/step_round_text.dart';
import 'package:agent_orchestration/presentation/time_phrases.dart';
import 'package:agent_orchestration/screens/chat/attached_picture.dart';
import 'package:agent_orchestration/screens/chat/chat_message_views.dart';
import 'package:agent_orchestration/screens/chat/entry_file_changes.dart';
import 'package:agent_orchestration/screens/chat/file_change_view.dart';
import 'package:agent_orchestration/screens/chat/reading_position_physics.dart';
import 'package:agent_orchestration/screens/chat/tool_step_view.dart';
import 'package:agent_orchestration/screens/chat/work_fold.dart';
import 'package:agent_orchestration/screens/chat/work_steps.dart';
import 'package:agent_orchestration/screens/chat/work_summary.dart';
import 'package:agent_orchestration/screens/shared/status_labels.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';
import 'package:agent_orchestration/widgets/log_block.dart';

class ConversationView extends StatelessWidget {
  const ConversationView({
    required this.run,
    required this.entries,
    required this.step,
    required this.runnerName,
    required this.currentAction,
    required this.onFileOpened,
    required this.readPicture,
    this.closing = const <Widget>[],
    super.key,
  });

  final Run run;
  final List<StepConversationEntry> entries;
  final RunStep step;
  final String runnerName;
  final String? currentAction;
  final ValueChanged<String> onFileOpened;
  final PictureReading readPicture;
  final List<Widget> closing;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildItems);
  }

  Widget _buildItems(BuildContext context, BoxConstraints limits) {
    final String? action = currentAction;
    final List<List<StepConversationEntry>> groups = groupFoldedWork(entries);
    if (entries.isEmpty && closing.isEmpty) {
      return SingleChildScrollView(child: _buildEmptyChat());
    }
    return Align(
      alignment: Alignment.topCenter,
      child: SingleChildScrollView(
        key: PageStorageKey<String>(step.name),
        reverse: true,
        primary: false,
        physics: const ReadingPositionPhysics(),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: AppSpacing.space5,
          children: <Widget>[
            for (int position = 0; position < groups.length; position += 1)
              KeyedSubtree(
                key: ValueKey<(DateTime, int)>((
                  groups[position].first.at,
                  position,
                )),
                child: _buildGroup(context, groups[position], limits.maxWidth),
              ),
            ...closing,
            if (action != null)
              WorkingAgentView(
                speaker: '${step.name} on $runnerName',
                action: action,
              ),
          ],
        ),
      ),
    );
  }

  Widget _buildEmptyChat() {
    return switch (step.status) {
      StepStatus.running => const EmptyState(
        title: 'The agent is starting',
        message:
            'What it says, runs and changes shows up here. You can write to '
            'it already.',
        action: null,
      ),
      StepStatus.waitingForApproval => const EmptyState(
        title: 'No messages yet',
        message: 'What this agent says, runs and changes shows up here.',
        action: null,
      ),
      StepStatus.waiting => const EmptyState(
        title: 'Not started yet',
        message:
            'What this agent says, runs and changes shows up here once it '
            'starts.',
        action: null,
      ),
      _ => const EmptyState(
        title: 'No messages',
        message: 'This agent wrote nothing in this run.',
        action: null,
      ),
    };
  }

  Widget _buildGroup(
    BuildContext context,
    List<StepConversationEntry> group,
    double availableWidth,
  ) {
    final StepConversationEntry entry = group.first;
    return switch (entry) {
      AgentSpeechEntry() => AgentMessageView(
        speaker: step.name,
        text: entry.speech,
        cursor: CursorVisibility.hidden,
        readPicture: readPicture,
        textStyle: buildRunMessageStyle(context),
      ),
      PersonMessageEntry() => UserMessageView(
        message: entry.message,
        runnerName: runnerName,
        availableWidth: availableWidth,
        readPicture: readPicture,
        textStyle: buildRunMessageStyle(context),
      ),
      EarlierRoundEntry() => _buildEarlierRound(context, entry),
      RunNoteEntry() => Text(
        '${formatClockTime(entry.at)} · ${entry.note.text}',
        style: context.textStyles.bodyMuted,
      ),
      ToolCallEntry() when !isFoldedWork(entry) => _buildFileChanges(
        entry,
        entry.answer,
      ),
      LoneToolOutputEntry() when !isFoldedWork(entry) => _buildFileChanges(
        entry,
        entry.answer,
      ),
      PlainLogEntry() ||
      ToolCallEntry() ||
      LoneToolOutputEntry() ||
      ToolNoteEntry() => _buildWork(group),
    };
  }

  Widget _buildWork(List<StepConversationEntry> work) {
    return WorkFold.open(
      title: describeWork(work),
      lines: <Widget>[
        for (final StepConversationEntry entry in work)
          ...buildWorkSteps(entry),
      ],
    );
  }

  Widget _buildFileChanges(StepConversationEntry entry, ToolAnswer? answer) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AppSpacing.space3,
      children: <Widget>[
        for (final EntryFileChange fileChange in listFileChanges(entry))
          _buildFileChange(fileChange),
        if (answer != null && answer.line.isError)
          ToolStepView(line: answer.line),
      ],
    );
  }

  Widget _buildFileChange(EntryFileChange fileChange) {
    final String? taskPath = fileChange.taskPath;
    if (taskPath == null) {
      return FileChangeView(
        change: fileChange.change,
        shownPath: fileChange.change.path,
        onFileOpened: null,
      );
    }
    final bool isDeleted = fileChange.change.kind == FileDiffKind.deleted;
    return FileChangeView(
      change: fileChange.change,
      shownPath: shortenTaskPath(run: run, path: taskPath),
      onFileOpened: isDeleted ? null : () => onFileOpened(taskPath),
    );
  }

  Widget _buildEarlierRound(BuildContext context, EarlierRoundEntry entry) {
    final String result = entry.round.result ?? '';
    return WorkFold.closed(
      title: describeEarlierRound(
        round: entry.round,
        roundNumber: entry.number,
        statusText: buildStepStatusLabel(entry.round.status).text,
      ),
      lines: <Widget>[
        if (result.isNotEmpty)
          Text(result, style: context.textStyles.smallMuted),
      ],
    );
  }
}
