import 'dart:async';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/terminal_repository.dart';

const String _terminalPrefix = 'terminal-';
const String _closedProblem = 'this terminal is not open';
const String _enterKey = '\r';

final class _FakeTerminal {
  _FakeTerminal(List<String> lines) : _lines = List<String>.of(lines);

  final List<String> _lines;
  int _version = 1;
  bool _isOpen = true;
  Completer<void> _change = Completer<void>();

  void _announceChange() {
    _version += 1;
    _change.complete();
    _change = Completer<void>();
  }

  RunnerTerminal _show() {
    return RunnerTerminal(
      lines: _lines,
      cursor: TerminalCursor(
        row: _lines.length - 1,
        textOffset: _lines.last.length,
      ),
      version: _version,
      isOpen: _isOpen,
      problem: null,
    );
  }

  void _type(String keys) {
    final List<String> typedLines = keys.split(_enterKey);
    _lines.last += typedLines.first;
    _lines.addAll(typedLines.skip(1));
    _announceChange();
  }

  void _endShell() {
    _isOpen = false;
    _announceChange();
  }
}

final class FakeTerminalRepository implements TerminalRepository {
  FakeTerminalRepository({
    required List<String> homeLines,
    required List<String> taskLines,
  }) : _homeLines = List<String>.unmodifiable(homeLines),
       _taskLines = List<String>.unmodifiable(taskLines);

  final List<String> _homeLines;
  final List<String> _taskLines;
  final Map<TerminalId, _FakeTerminal> _terminals =
      <TerminalId, _FakeTerminal>{};
  int _openedCount = 0;

  @override
  Future<TerminalId> open({
    required TerminalPlace place,
    required TerminalSize size,
  }) async {
    _openedCount += 1;
    final TerminalId terminalId = TerminalId('$_terminalPrefix$_openedCount');
    _terminals[terminalId] = _FakeTerminal(
      place.runId == null ? _homeLines : _taskLines,
    );
    return terminalId;
  }

  @override
  Future<RunnerTerminal> readNewerThan({
    required TerminalId terminalId,
    required int seenVersion,
  }) async {
    final _FakeTerminal terminal = _findTerminal(terminalId);
    if (terminal._version <= seenVersion) {
      await terminal._change.future;
    }
    return terminal._show();
  }

  @override
  Future<void> type({
    required TerminalId terminalId,
    required String keys,
  }) async {
    _findTerminal(terminalId)._type(keys);
  }

  @override
  Future<void> resize({
    required TerminalId terminalId,
    required TerminalSize size,
  }) async {
    _findTerminal(terminalId)._announceChange();
  }

  @override
  Future<void> close(TerminalId terminalId) async {
    _terminals.remove(terminalId)?._endShell();
  }

  _FakeTerminal _findTerminal(TerminalId terminalId) {
    final _FakeTerminal? terminal = _terminals[terminalId];
    if (terminal == null) {
      throw PeopleFacingRefusal(_closedProblem);
    }
    return terminal;
  }
}
