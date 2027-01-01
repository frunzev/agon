import 'dart:async';

import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/chat/unsent_text.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:agent_orchestration/shared/data/rules/unicode_white_space.dart';
import 'package:agent_orchestration/shared/parts/submit_refusal.dart';
import 'package:flutter/widgets.dart';

typedef MessageSending = Future<SubmitRefusal?> Function(String text);

final class MessageDraft extends ChangeNotifier {
  final TextEditingController text = TextEditingController();
  bool _isSending = false;
  bool _isDisposed = false;
  SubmitRefusal? _refusal;

  bool get isSending => _isSending;

  SubmitRefusal? get refusal => _refusal;

  String writeWith(MessageFiles? files) {
    return writeAttachedFiles(
      text: trimUnicodeWhiteSpace(text.text),
      files: files?.files ?? const <AttachedFile>[],
    );
  }

  Future<void> send({
    required MessageSending onSend,
    required MessageFiles? files,
  }) async {
    final String typedText = text.text;
    final List<AttachedFile> sentFiles =
        files?.files ?? const <AttachedFile>[];
    final String message = writeWith(files);
    if (message.isEmpty || _isSending) {
      return;
    }

    _isSending = true;
    _refusal = null;
    notifyListeners();
    final SubmitRefusal? refusal;
    try {
      refusal = await onSend(message);
    } finally {
      _isSending = false;
      _tellListeners();
    }

    if (_isDisposed) {
      return;
    }
    if (refusal == null) {
      _clearSentText(typedText);
      files?.forget(sentFiles);
    } else {
      _refusal = refusal;
      notifyListeners();
    }
  }

  @override
  void dispose() {
    _isDisposed = true;
    text.dispose();
    super.dispose();
  }

  void _tellListeners() {
    if (!_isDisposed) {
      notifyListeners();
    }
  }

  void _clearSentText(String sentText) {
    final String written = text.text;
    final String unsentText = findUnsentText(
      text: written,
      sentText: sentText,
    );
    if (unsentText != written) {
      text.value = TextEditingValue(
        text: unsentText,
        selection: TextSelection.collapsed(offset: unsentText.length),
      );
    }
  }
}
