import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/rules/unicode_white_space.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/forms/message_composer_bar.dart';
import 'package:agent_orchestration/widgets/forms/message_field.dart';

typedef MessageSending = Future<ActionOutcome> Function(String text);

class ChatComposer extends StatefulWidget {
  const ChatComposer({
    required this.onSend,
    this.agentName = 'the agent',
    super.key,
  });

  final MessageSending onSend;
  final String agentName;

  @override
  State<ChatComposer> createState() => _ChatComposerState();
}

class _ChatComposerState extends State<ChatComposer> {
  final TextEditingController _messageController = TextEditingController();
  final FocusNode _messageFocusNode = FocusNode();
  bool _isSending = false;

  @override
  void initState() {
    super.initState();
    _messageFocusNode.requestFocus();
  }

  @override
  void dispose() {
    _messageController.dispose();
    _messageFocusNode.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final VoidCallback? sendTypedMessage = _isSending
        ? null
        : () => unawaited(_send());

    return MessageComposerBar(
      messageField: MessageField(
        controller: _messageController,
        focusNode: _messageFocusNode,
        hintText: 'Message ${widget.agentName}',
        fieldLabel: 'Message to ${widget.agentName}',
        onSend: sendTypedMessage,
      ),
      sendButton: AppButton.primary(
        label: 'Send',
        icon: AppIconKind.send,
        onPressed: sendTypedMessage,
      ),
    );
  }

  Future<void> _send() async {
    final String message = trimUnicodeWhiteSpace(_messageController.text);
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
    final bool isSentTextStillTyped =
        trimUnicodeWhiteSpace(_messageController.text) == sentMessage;
    if (isSentTextStillTyped) {
      _messageController.clear();
    }
  }
}
