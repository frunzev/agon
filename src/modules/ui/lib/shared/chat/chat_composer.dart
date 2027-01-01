import 'dart:async';

import 'package:agent_orchestration/shared/chat/composer_hint.dart';
import 'package:agent_orchestration/shared/chat/message_draft.dart';
import 'package:agent_orchestration/shared/chat/message_file_views.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/chat/microphone_button.dart';
import 'package:agent_orchestration/shared/chat/suggestion_list.dart';
import 'package:agent_orchestration/shared/chat/unsent_message_note.dart';
import 'package:agent_orchestration/shared/data/models/message_suggestion.dart';
import 'package:agent_orchestration/shared/data/rules/item_mentions.dart';
import 'package:agent_orchestration/shared/data/rules/slash_commands.dart';
import 'package:agent_orchestration/shared/data/rules/suggestion_choice.dart';
import 'package:agent_orchestration/shared/desktop/voice.dart';
import 'package:agent_orchestration/shared/parts/submit_refusal.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:agent_orchestration/shared/widgets/forms/message_composer_bar.dart';
import 'package:agent_orchestration/shared/widgets/forms/message_field.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

const ValueKey<String> _boxKey = ValueKey<String>('message box');
final Map<LogicalKeyboardKey, int> _suggestionSteps =
    <LogicalKeyboardKey, int>{
      LogicalKeyboardKey.arrowUp: -1,
      LogicalKeyboardKey.arrowDown: 1,
    };

class ChatComposer extends StatefulWidget {
  const ChatComposer({
    required this.onSend,
    this.onStop,
    this.agentName = 'the agent',
    this.hint,
    this.contextRow,
    this.files,
    this.notes = const <Widget>[],
    this.settings = const <Widget>[],
    this.slashCommands = const <String>[],
    this.mentionable = const <MessageSuggestion>[],
    this.focusNode,
    this.draft,
    this.voice,
    super.key,
  });

  final MessageSending onSend;
  final VoidCallback? onStop;
  final String agentName;
  final String? hint;
  final Widget? contextRow;
  final MessageFiles? files;
  final List<Widget> notes;
  final List<Widget> settings;
  final List<String> slashCommands;
  final List<MessageSuggestion> mentionable;
  final FocusNode? focusNode;
  final MessageDraft? draft;
  final Voice? voice;

  @override
  State<ChatComposer> createState() => _ChatComposerState();
}

class _ChatComposerState extends State<ChatComposer> {
  final MessageDraft _ownDraft = MessageDraft();
  final FocusNode _ownFocusNode = FocusNode();
  MessageSuggestion? _pointedSuggestion;

  FocusNode get _messageFocusNode => widget.focusNode ?? _ownFocusNode;

  MessageDraft get _draft => widget.draft ?? _ownDraft;

  TextEditingController get _messageController => _draft.text;

  @override
  void dispose() {
    _ownDraft.dispose();
    _ownFocusNode.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable?>[
        _draft,
        _messageController,
        widget.files,
      ]),
      builder: _buildWithSuggestions,
    );
  }

  Widget _buildWithSuggestions(BuildContext context, Widget? _) {
    final String typedText = _messageController.text;
    final List<MessageSuggestion> suggestions = <MessageSuggestion>[
      ...findSlashCommands(
        typedText: typedText,
        commands: widget.slashCommands,
      ),
      ...findMentions(typedText: typedText, mentionable: widget.mentionable),
    ];
    final MessageSuggestion? selected = _findSelected(suggestions);
    final bool isCompleting = selected != null && selected.label != typedText;

    return Focus(
      canRequestFocus: false,
      skipTraversal: true,
      onKeyEvent: (FocusNode _, KeyEvent event) =>
          _moveThroughSuggestions(event, suggestions),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: AppSpacing.space2,
        children: <Widget>[
          if (selected != null)
            SuggestionList(
              suggestions: suggestions,
              selected: selected,
              onChosen: _writeSuggestion,
            ),
          KeyedSubtree(
            key: _boxKey,
            child: _buildBox(
              isCompleting
                  ? () => _writeSuggestion(selected)
                  : _offerSending(),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildBox(VoidCallback? onEnter) {
    final SubmitRefusal? refusal = _draft.refusal;
    final MessageFiles? files = widget.files;
    final Voice? voice = widget.voice;
    final String agentHint = widget.onStop == null
        ? describeIdleAgentHint(widget.agentName)
        : describeWorkingAgentHint(widget.agentName);

    return MessageComposerBar(
      contextRow: buildMessageContext(
        contextRow: widget.contextRow,
        files: files,
      ),
      addButton: files == null ? null : AddFileButton(files: files),
      notes: widget.notes,
      problemNote: refusal == null
          ? null
          : UnsentMessageNote(
              explanation: refusal.explanation,
              onTryAgain: _offerSending(),
            ),
      messageField: MessageField.bare(
        controller: _messageController,
        focusNode: _messageFocusNode,
        hintText: widget.hint ?? agentHint,
        fieldLabel: 'Message to ${widget.agentName}',
        onSend: onEnter,
      ),
      settings: widget.settings,
      microphoneButton: voice == null
          ? null
          : MicrophoneButton(
              voice: voice,
              message: _messageController,
              isSending: _draft.isSending,
              onSaid: () => _offerSending()?.call(),
            ),
      sendButton: _buildButton(),
    );
  }

  MessageSuggestion? _findSelected(List<MessageSuggestion> suggestions) {
    return findSelectedSuggestion(
      suggestions: suggestions,
      pointed: _pointedSuggestion,
      typedText: _messageController.text,
    );
  }

  KeyEventResult _moveThroughSuggestions(
    KeyEvent event,
    List<MessageSuggestion> suggestions,
  ) {
    final int? step = _suggestionSteps[event.logicalKey];
    final MessageSuggestion? selected = _findSelected(suggestions);
    if (event is KeyUpEvent || step == null || selected == null) {
      return KeyEventResult.ignored;
    }

    final int position = suggestions.indexOf(selected) + step;
    setState(() {
      _pointedSuggestion = suggestions[position % suggestions.length];
    });
    return KeyEventResult.handled;
  }

  void _writeSuggestion(MessageSuggestion suggestion) {
    final String typedText = _messageController.text;
    final bool isMention = widget.mentionable.contains(suggestion);
    final String message = isMention
        ? writeMention(typedText: typedText, name: suggestion.label)
        : '${suggestion.label} ';
    _messageController.value = TextEditingValue(
      text: message,
      selection: TextSelection.collapsed(offset: message.length),
    );
    _messageFocusNode.requestFocus();
    setState(() => _pointedSuggestion = null);
  }

  VoidCallback? _offerSending() {
    final bool isAddingFiles = widget.files?.isAdding ?? false;
    return _draft.isSending || isAddingFiles ? null : () => unawaited(_send());
  }

  Widget _buildButton() {
    final VoidCallback? onStop = widget.onStop;
    if (_draft.writeWith(widget.files).isNotEmpty) {
      return ComposerButton(
        kind: ComposerButtonKind.send,
        onPressed: _offerSending(),
      );
    }
    if (onStop != null) {
      return ComposerButton(kind: ComposerButtonKind.stop, onPressed: onStop);
    }
    return ComposerButton(
      kind: ComposerButtonKind.sendWithoutText,
      onPressed: _offerSending(),
    );
  }

  Future<void> _send() {
    _messageFocusNode.requestFocus();
    return _draft.send(onSend: widget.onSend, files: widget.files);
  }
}
