import 'package:agent_orchestration/features/agents/talk_with_agon/agon_answers.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_views.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_reply.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_shown_page.dart';
import 'package:agent_orchestration/shared/chat/chat_message_views.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/log_block.dart';
import 'package:flutter/widgets.dart';

const String _introduction =
    'Tell me what you want done. I create, change and run everything in the '
    'app, and I talk with its agents.';
const List<String> _ideas = <String>[
  'What needs me?',
  'What is running?',
  'Build a new workflow',
  'Run the tests every night',
];
const String _stoppedText =
    'Agon stopped before it answered. Write again to go on.';

class AgonChatView extends StatelessWidget {
  const AgonChatView({
    required this.dependencies,
    required this.onItemOpened,
    required this.onIdeaChosen,
    super.key,
  });

  final AppDependencies dependencies;
  final AgonItemOpening onItemOpened;
  final ValueChanged<String> onIdeaChosen;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        dependencies.agonRepository,
        dependencies.taskRepository,
        dependencies.personStepRepository,
        dependencies.jobRepository,
        dependencies.projectRepository,
        dependencies.workflowRepository,
        dependencies.skillRepository,
        dependencies.ruleRepository,
      ]),
      builder: (BuildContext _, Widget? _) =>
          LayoutBuilder(builder: _buildMessages),
    );
  }

  Widget _buildMessages(BuildContext context, BoxConstraints limits) {
    final AgonChat? chat = dependencies.agonRepository.chat;
    if (chat == null) {
      return _buildIntroduction(context);
    }

    final List<String> openAnswers = listOpenAnswers(chat);
    final String? problem = chat.problem;
    final List<Widget> views = <Widget>[
      for (final ChatMessage message in chat.messages)
        ?_buildMessage(context, message, limits.maxWidth),
      if (chat.turn == AgonTurn.working)
        AgentMessageView(
          speaker: productName,
          text: '',
          cursor: CursorVisibility.shown,
          readPicture: dependencies.agonRepository.readPicture,
          textStyle: context.textStyles.body,
        ),
      if (openAnswers.isNotEmpty) _buildChoices(openAnswers),
      if (chat.turn == AgonTurn.stopped) ...<Widget>[
        Text(_stoppedText, style: context.textStyles.bodyMuted),
        if (problem != null)
          Text(capitalizeFirstLetter(problem), style: context.textStyles.body),
      ],
    ];
    return Align(
      alignment: Alignment.topCenter,
      heightFactor: 1,
      child: ListView.separated(
        reverse: true,
        shrinkWrap: true,
        padding: EdgeInsets.zero,
        itemCount: views.length,
        separatorBuilder: (BuildContext _, int _) =>
            const SizedBox(height: AppSpacing.space4),
        itemBuilder: (BuildContext _, int index) =>
            views[views.length - 1 - index],
      ),
    );
  }

  Widget _buildIntroduction(BuildContext context) {
    return SingleChildScrollView(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpacing.space4,
        children: <Widget>[
          Padding(
            padding: const EdgeInsets.all(AppSpacing.space2),
            child: Text(_introduction, style: context.textStyles.bodyMuted),
          ),
          _buildChoices(_ideas),
        ],
      ),
    );
  }

  Widget _buildChoices(List<String> choices) {
    return Padding(
      padding: const EdgeInsets.all(AppSpacing.space2),
      child: Wrap(
        spacing: AppSpacing.space2,
        runSpacing: AppSpacing.space2,
        children: <Widget>[
          for (final String choice in choices)
            AppButton.secondary(
              label: choice,
              onPressed: () => onIdeaChosen(choice),
            ),
        ],
      ),
    );
  }

  Widget? _buildMessage(
    BuildContext context,
    ChatMessage message,
    double availableWidth,
  ) {
    if (message.author == ChatAuthor.tool) {
      return null;
    }

    final AgonNote? note = message.author == ChatAuthor.you
        ? readAgonNote(message.text)
        : null;
    if (note != null) {
      return AgonNoteView(
        note: note,
        dependencies: dependencies,
        onItemOpened: onItemOpened,
      );
    }
    if (message.author == ChatAuthor.you) {
      return UserMessageView(
        message: ChatMessage(
          at: message.at,
          author: message.author,
          text: readUserWords(message.text),
          isError: message.isError,
          waitingToSend: message.waitingToSend,
        ),
        runnerName: productName,
        availableWidth: availableWidth,
        readPicture: dependencies.agonRepository.readPicture,
        textStyle: context.textStyles.body,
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
      readPicture: dependencies.agonRepository.readPicture,
      textStyle: context.textStyles.body,
    );
  }
}
