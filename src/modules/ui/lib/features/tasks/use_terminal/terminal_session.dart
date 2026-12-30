import 'dart:async';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/data/repository/terminal_repository.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/parts/submit_refusal.dart';
import 'package:flutter/foundation.dart';

const String _terminalLabel = 'The terminal';
const int _versionBeforeFirstRead = 0;
const int mostCharactersPerMessage = 16000;

final class TerminalSession extends ChangeNotifier {
  TerminalSession({
    required TerminalRepository repository,
    required TerminalPlace place,
  }) : _repository = repository,
       _place = place;

  final TerminalRepository _repository;
  final TerminalPlace _place;
  TerminalId? _terminalId;
  RunnerTerminal? _terminal;
  SubmitRefusal? _refusal;
  TerminalSize? _fittedSize;
  TerminalSize? _sentSize;
  String _unsentKeys = '';
  bool _isDisposed = false;
  Future<void> _lastAction = Future<void>.value();

  RunnerTerminal? get terminal => _terminal;

  SubmitRefusal? get refusal => _refusal;

  void fitTo(TerminalSize size) {
    final TerminalSize? earlierSize = _fittedSize;
    if (size == earlierSize) {
      return;
    }
    _fittedSize = size;
    _runAfterEarlierActions(earlierSize == null ? _open : _sendSize);
  }

  void type(String keys) {
    final RunnerTerminal? shown = _terminal;
    if (shown != null && !shown.isOpen) {
      return;
    }
    _unsentKeys += keys;
    _runAfterEarlierActions(_sendKeys);
  }

  @override
  void dispose() {
    _isDisposed = true;
    _runAfterEarlierActions(_close);
    super.dispose();
  }

  void _runAfterEarlierActions(PersonAction action) {
    _lastAction = _lastAction.whenComplete(() => _keepRefusal(action));
  }

  Future<void> _keepRefusal(PersonAction action) async {
    final SubmitRefusal? refusal = await catchRefusal(
      actionLabel: _terminalLabel,
      action: action,
    );
    if (refusal == null || _isDisposed) {
      return;
    }
    _refusal = refusal;
    notifyListeners();
  }

  Future<void> _open() async {
    final TerminalSize size = _fittedSize!;
    final TerminalId terminalId = await _repository.open(
      place: _place,
      size: size,
    );
    _sentSize = size;
    _terminalId = terminalId;
    unawaited(_keepRefusal(() => _follow(terminalId)));
  }

  Future<void> _follow(TerminalId terminalId) async {
    int seenVersion = _versionBeforeFirstRead;
    bool isOpen = true;
    while (isOpen && !_isDisposed) {
      final RunnerTerminal newest = await _repository.readNewerThan(
        terminalId: terminalId,
        seenVersion: seenVersion,
      );
      if (newest.version > seenVersion && !_isDisposed) {
        _terminal = newest;
        notifyListeners();
      }
      seenVersion = newest.version;
      isOpen = newest.isOpen;
    }
  }

  Future<void> _sendSize() async {
    final TerminalId? terminalId = _terminalId;
    final TerminalSize size = _fittedSize!;
    if (terminalId == null || size == _sentSize) {
      return;
    }
    _sentSize = size;
    await _repository.resize(terminalId: terminalId, size: size);
  }

  Future<void> _sendKeys() async {
    final TerminalId? terminalId = _terminalId;
    if (terminalId == null) {
      return;
    }
    while (_unsentKeys.isNotEmpty) {
      final String keys = String.fromCharCodes(
        _unsentKeys.runes.take(mostCharactersPerMessage),
      );
      _unsentKeys = _unsentKeys.substring(keys.length);
      await _repository.type(terminalId: terminalId, keys: keys);
    }
  }

  Future<void> _close() async {
    final TerminalId? terminalId = _terminalId;
    if (terminalId != null) {
      await _repository.close(terminalId);
    }
  }
}
