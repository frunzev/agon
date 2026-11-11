import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/screens/chat/chat_message_views.dart';
import 'package:agent_orchestration/screens/chat/tool_call_view.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';
import 'package:agent_orchestration/widgets/log_block.dart';

class ConversationView extends StatelessWidget {
  const ConversationView({
    required this.entries,
    required this.runnerName,
    required this.agentActivity,
    super.key,
  });

  final List<StepConversationEntry> entries;
  final String runnerName;
  final AgentActivity agentActivity;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildItems);
  }

  Widget _buildItems(BuildContext context, BoxConstraints limits) {
    final List<Widget> items = <Widget>[
      for (int index = 0; index < entries.length; index += 1)
        _buildEntry(index, limits.maxWidth),
    ];
    if (_isWorkingBeforeItsNextWords()) {
      items.add(_buildWorkingAgentLine());
    }

    if (items.isEmpty) {
      return const SingleChildScrollView(
        child: EmptyState(
          title: 'No messages yet',
          message:
              "The agent's replies and the commands it runs show up here as "
              'it works.',
          action: null,
        ),
      );
    }

    return Align(
      alignment: Alignment.topCenter,
      child: ListView.separated(
        reverse: true,
        shrinkWrap: true,
        padding: const EdgeInsets.only(bottom: AppSpacing.space4),
        itemCount: items.length,
        separatorBuilder: _buildSeparator,
        itemBuilder: (BuildContext _, int index) =>
            items[items.length - 1 - index],
      ),
    );
  }

  Widget _buildSeparator(BuildContext context, int index) {
    return const SizedBox(height: AppSpacing.space4);
  }

  Widget _buildEntry(int index, double availableWidth) {
    final StepConversationEntry entry = entries[index];

    switch (entry) {
      case AgentSpeechEntry():
        final bool isNewest = index == entries.length - 1;
        final bool isReplying =
            agentActivity == AgentActivity.replying && isNewest;
        return AgentMessageView(
          text: entry.speech,
          cursor: isReplying
              ? CursorVisibility.shown
              : CursorVisibility.hidden,
        );
      case PlainLogEntry():
        return LogLineView(line: entry.line);
      case ToolCallEntry():
        return ToolCallView(entry: entry);
      case LoneToolOutputEntry():
        return LoneToolOutputView(answer: entry.answer);
      case PersonMessageEntry():
        return UserMessageView(
          message: entry.message,
          runnerName: runnerName,
          availableWidth: availableWidth,
        );
      case ToolNoteEntry():
        return ToolNoteView(note: entry.message);
    }
  }

  bool _isWorkingBeforeItsNextWords() {
    if (agentActivity != AgentActivity.replying) {
      return false;
    }
    if (entries.isEmpty) {
      return true;
    }
    return entries.last is! AgentSpeechEntry;
  }

  Widget _buildWorkingAgentLine() {
    return const AgentMessageView(text: '', cursor: CursorVisibility.shown);
  }
}
