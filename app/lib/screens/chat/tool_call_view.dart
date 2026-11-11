import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/screens/chat/chat_message_views.dart';
import 'package:agent_orchestration/screens/chat/file_change_view.dart';
import 'package:agent_orchestration/screens/chat/tool_text_block.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/gaps.dart';
import 'package:agent_orchestration/widgets/log_block.dart';

const EdgeInsets _detailsIndent = EdgeInsets.only(
  left: AppSizes.iconSmall + AppSpacing.space2,
);

LineTone _toneOfAnswer(ToolAnswer answer) {
  return answer.line.isError ? LineTone.danger : LineTone.normal;
}

Widget _buildToolSummary({
  required Widget headline,
  required List<Widget> details,
}) {
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: spaceVertically(<Widget>[
      headline,
      if (details.isNotEmpty)
        Padding(
          padding: _detailsIndent,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: spaceVertically(details, AppSpacing.space2),
          ),
        ),
    ], AppSpacing.space2),
  );
}

class ToolCallView extends StatelessWidget {
  const ToolCallView({required this.entry, super.key});

  final ToolCallEntry entry;

  @override
  Widget build(BuildContext context) {
    final ToolCall call = entry.call;
    final ToolAnswer? answer = entry.answer;
    final bool showsInput = call.fileChanges.isEmpty && call.input.isNotEmpty;

    return _buildToolSummary(
      headline: LogLineView(line: entry.line),
      details: <Widget>[
        if (showsInput) ToolTextBlock(text: call.input, tone: LineTone.normal),
        for (final FileChange change in call.fileChanges)
          FileChangeView(change: change),
        if (answer != null && answer.output.text.isNotEmpty)
          ToolTextBlock(text: answer.output.text, tone: _toneOfAnswer(answer)),
      ],
    );
  }
}

class LoneToolOutputView extends StatelessWidget {
  const LoneToolOutputView({required this.answer, super.key});

  final ToolAnswer answer;

  @override
  Widget build(BuildContext context) {
    return _buildToolSummary(
      headline: LogLineView(line: answer.line),
      details: <Widget>[
        if (answer.output.text.isNotEmpty)
          ToolTextBlock(text: answer.output.text, tone: _toneOfAnswer(answer)),
      ],
    );
  }
}
