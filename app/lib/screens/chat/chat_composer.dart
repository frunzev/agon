import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'package:agent_orchestration/data/rules/slash_commands.dart';
import 'package:agent_orchestration/data/rules/unicode_white_space.dart';
import 'package:agent_orchestration/screens/chat/slash_command_list.dart';
import 'package:agent_orchestration/screens/chat/unsent_message_note.dart';
import 'package:agent_orchestration/screens/shared/submit_refusal.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/forms/composer_button.dart';
import 'package:agent_orchestration/widgets/forms/message_composer_bar.dart';
import 'package:agent_orchestration/widgets/forms/message_field.dart';

const ValueKey<String> _boxKey = ValueKey<String>('message box');
final Map<LogicalKeyboardKey, int> _suggestionSteps =
    <LogicalKeyboardKey, int>{
      LogicalKeyboardKey.arrowUp: -1,
      LogicalKeyboardKey.arrowDown: 1,
    };

typedef MessageSending = Future<SubmitRefusal?> Function(String text);

class ChatComposer extends StatefulWidget {
  const ChatComposer({
    required this.onSend,
    this.onStop,
    this.agentName = 'the agent',
    this.hint,
    this.contextRow,
    this.notes = const <Widget>[],
    this.settings = const <Widget>[],
    this.slashCommands = const <String>[],
    this.focusNode,
    this.messageController,
    super.key,
  });

  final MessageSending onSend;
  final VoidCallback? onStop;
  final String agentName;
  final String? hint;
  final Widget? contextRow;
  final List<Widget> notes;
  final List<Widget> settings;
  final List<String> slashCommands;
  final FocusNode? focusNode;
  final TextEditingController? messageController;

  @override
  State<ChatComposer> createState() => _ChatComposerState();
}

class _ChatComposerState extends State<ChatComposer> {
  final TextEditingController _ownMessageController = TextEditingController();
  final FocusNode _ownFocusNode = FocusNode();
  bool _isSending = false;
  SubmitRefusal? _refusal;
  String? _chosenCommand;

  FocusNode get _messageFocusNode => widget.focusNode ?? _ownFocusNode;

  TextEditingController get _messageController =>
      widget.messageController ?? _ownMessageController;

  @override
  void initState() {
    super.initState();
    if (widget.focusNode == null) {
      _ownFocusNode.requestFocus();
    }
  }

  @override
  void dispose() {
    _ownMessageController.dispose();
    _ownFocusNode.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: _messageController,
      builder: _buildWithSuggestions,
    );
  }

  Widget _buildWithSuggestions(BuildContext context, Widget? _) {
    final String typedText = _messageController.text;
    final List<String> suggestions = findSlashCommands(
      typedText: typedText,
      commands: widget.slashCommands,
    );
    final String? selectedCommand = _findSelectedCommand(suggestions);
    final bool isCompletingCommand =
        selectedCommand != null && selectedCommand != typedText;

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
          if (selectedCommand != null)
            SlashCommandList(
              commands: suggestions,
              selectedCommand: selectedCommand,
              onChosen: _writeCommand,
            ),
          KeyedSubtree(
            key: _boxKey,
            child: _buildBox(
              isCompletingCommand
                  ? () => _writeCommand(selectedCommand)
                  : _offerSending(),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildBox(VoidCallback? onEnter) {
    final SubmitRefusal? refusal = _refusal;
    return MessageComposerBar(
      contextRow: widget.contextRow,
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
        hintText: _describeHint(),
        fieldLabel: 'Message to ${widget.agentName}',
        onSend: onEnter,
      ),
      settings: widget.settings,
      sendButton: _buildButton(),
    );
  }

  String _describeHint() {
    final String? hint = widget.hint;
    if (hint != null) {
      return hint;
    }
    if (widget.onStop != null) {
      return 'Write to ${widget.agentName} while it works';
    }
    return 'Message ${widget.agentName}';
  }

  String? _findSelectedCommand(List<String> suggestions) {
    for (final String? command in <String?>[
      _chosenCommand,
      _messageController.text,
    ]) {
      if (suggestions.contains(command)) {
        return command;
      }
    }
    return suggestions.firstOrNull;
  }

  KeyEventResult _moveThroughSuggestions(
    KeyEvent event,
    List<String> suggestions,
  ) {
    final int? step = _suggestionSteps[event.logicalKey];
    final String? selectedCommand = _findSelectedCommand(suggestions);
    if (event is KeyUpEvent || step == null || selectedCommand == null) {
      return KeyEventResult.ignored;
    }

    final int position = suggestions.indexOf(selectedCommand) + step;
    setState(() {
      _chosenCommand = suggestions[position % suggestions.length];
    });
    return KeyEventResult.handled;
  }

  void _writeCommand(String command) {
    final String message = '$command ';
    _messageController.value = TextEditingValue(
      text: message,
      selection: TextSelection.collapsed(offset: message.length),
    );
    _messageFocusNode.requestFocus();
    setState(() => _chosenCommand = null);
  }

  VoidCallback? _offerSending() {
    return _isSending ? null : () => unawaited(_send());
  }

  Widget _buildButton() {
    final VoidCallback? onStop = widget.onStop;
    final bool hasText = _readTypedMessage().isNotEmpty;
    if (hasText) {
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

  String _readTypedMessage() => trimUnicodeWhiteSpace(_messageController.text);

  Future<void> _send() async {
    final String message = _readTypedMessage();
    if (message.isEmpty) {
      return;
    }

    setState(() {
      _isSending = true;
      _refusal = null;
    });
    _messageFocusNode.requestFocus();
    final SubmitRefusal? refusal;
    try {
      refusal = await widget.onSend(message);
    } finally {
      if (mounted) {
        setState(() => _isSending = false);
      }
    }

    if (!mounted) {
      return;
    }
    if (refusal == null) {
      _clearSentMessage(message);
    } else {
      setState(() => _refusal = refusal);
    }
  }

  void _clearSentMessage(String sentMessage) {
    final bool isSentTextStillTyped = _readTypedMessage() == sentMessage;
    if (isSentTextStillTyped) {
      _messageController.clear();
    }
  }
}
