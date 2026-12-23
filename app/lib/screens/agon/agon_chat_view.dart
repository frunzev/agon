import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/agon/agon_note.dart';
import 'package:agent_orchestration/agon/agon_reply.dart';
import 'package:agent_orchestration/agon/agon_shown_page.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/repository/agon_repository.dart';
import 'package:agent_orchestration/product_name.dart';
import 'package:agent_orchestration/screens/agon/agon_message_views.dart';
import 'package:agent_orchestration/screens/chat/chat_message_views.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/widgets/log_block.dart';

const String _introduction =
    'Tell me what you want done. I create and change tasks, jobs, workflows, '
    'skills, rules and projects, start them, and talk with their agents.';
const String _stoppedText =
    'Agon stopped before it answered. Write again to go on.';

class AgonChatView extends StatelessWidget {
  const AgonChatView({
    required this.agonRepository,
    required this.onItemOpened,
    super.key,
  });

  final AgonRepository agonRepository;
  final AgonItemOpening onItemOpened;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: agonRepository,
      builder: (BuildContext _, Widget? _) =>
          LayoutBuilder(builder: _buildMessages),
    );
  }

  Widget _buildMessages(BuildContext context, BoxConstraints limits) {
    final AgonChat? chat = agonRepository.chat;
    if (chat == null) {
      return const Align(
        alignment: Alignment.topLeft,
        child: Text(_introduction, style: AppTextStyles.bodyMuted),
      );
    }

    final List<Widget> views = <Widget>[
      for (final ChatMessage message in chat.messages)
        ?_buildMessage(message, limits.maxWidth),
      if (chat.turn == AgonTurn.working)
        const AgentMessageView(
          speaker: productName,
          text: '',
          cursor: CursorVisibility.shown,
        ),
      if (chat.turn == AgonTurn.stopped)
        const Text(_stoppedText, style: AppTextStyles.bodyMuted),
    ];
    return Align(
      alignment: Alignment.topCenter,
      child: ListView.separated(
        reverse: true,
        shrinkWrap: true,
        padding: const EdgeInsets.only(bottom: AppSpacing.space4),
        itemCount: views.length,
        separatorBuilder: (BuildContext _, int _) =>
            const SizedBox(height: AppSpacing.space4),
        itemBuilder: (BuildContext _, int index) =>
            views[views.length - 1 - index],
      ),
    );
  }

  Widget? _buildMessage(ChatMessage message, double availableWidth) {
    final AgonNote? note = readAgonNote(message.text);
    if (note != null) {
      return AgonNoteView(note: note, onItemOpened: onItemOpened);
    }
    if (message.author == ChatAuthor.you) {
      return UserMessageView(
        message: message.withText(readUserWords(message.text)),
        runnerName: productName,
        availableWidth: availableWidth,
      );
    }

    final String speech = readAgonSpeech(message.text);
    if (speech.isEmpty) {
      return null;
    }
    return AgentMessageView(
      speaker: productName,
      text: speech,
      cursor: CursorVisibility.hidden,
    );
  }
}
