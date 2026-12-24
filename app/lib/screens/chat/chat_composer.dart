import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/rules/unicode_white_space.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/widgets/forms/composer_button.dart';
import 'package:agent_orchestration/widgets/forms/message_composer_bar.dart';
import 'package:agent_orchestration/widgets/forms/message_field.dart';

typedef MessageSending = Future<ActionOutcome> Function(String text);

class ChatComposer extends StatefulWidget {
  const ChatComposer({
    required this.onSend,
    this.onStop,
    this.agentName = 'the agent',
    this.idleHint,
    this.contextRow,
    this.notes = const <Widget>[],
    this.settings = const <Widget>[],
    this.focusNode,
    this.messageController,
    super.key,
  });

  final MessageSending onSend;
  final VoidCallback? onStop;
  final String agentName;
  final String? idleHint;
  final Widget? contextRow;
  final List<Widget> notes;
  final List<Widget> settings;
  final FocusNode? focusNode;
  final TextEditingController? messageController;

  @override
  State<ChatComposer> createState() => _ChatComposerState();
}

class _ChatComposerState extends State<ChatComposer> {
  final TextEditingController _ownMessageController = TextEditingController();
  final FocusNode _ownFocusNode = FocusNode();
  bool _isSending = false;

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
    return MessageComposerBar(
      contextRow: widget.contextRow,
      notes: widget.notes,
      messageField: MessageField.bare(
        controller: _messageController,
        focusNode: _messageFocusNode,
        hintText: _describeHint(),
        fieldLabel: 'Message to ${widget.agentName}',
        onSend: _offerSending(),
      ),
      settings: widget.settings,
      sendButton: ListenableBuilder(
        listenable: _messageController,
        builder: _buildButton,
      ),
    );
  }

  String _describeHint() {
    if (widget.onStop != null) {
      return 'Write to ${widget.agentName} while it works';
    }
    return widget.idleHint ?? 'Message ${widget.agentName}';
  }

  VoidCallback? _offerSending() {
    return _isSending ? null : () => unawaited(_send());
  }

  Widget _buildButton(BuildContext context, Widget? _) {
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

    setState(() => _isSending = true);
    _messageFocusNode.requestFocus();
    final ActionOutcome outcome;
    try {
      outcome = await widget.onSend(message);
    } finally {
      if (mounted) {
        setState(() => _isSending = false);
      }
    }

    if (outcome == ActionOutcome.done && mounted) {
      _clearSentMessage(message);
    }
  }

  void _clearSentMessage(String sentMessage) {
    final bool isSentTextStillTyped = _readTypedMessage() == sentMessage;
    if (isSentTextStillTyped) {
      _messageController.clear();
    }
  }
}
