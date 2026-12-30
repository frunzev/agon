import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/data/repository/terminal_repository.dart';

final class WatchedTerminal {
  WatchedTerminal({required this.place});

  final TerminalPlace place;
  String typedKeys = '';
}

final class WatchedTerminals implements TerminalRepository {
  WatchedTerminals(this._terminals);

  final TerminalRepository _terminals;
  final Map<TerminalId, WatchedTerminal> _openTerminals =
      <TerminalId, WatchedTerminal>{};

  List<WatchedTerminal> get openTerminals {
    return List<WatchedTerminal>.unmodifiable(_openTerminals.values);
  }

  Future<void> endEveryShell() async {
    for (final TerminalId terminalId in _openTerminals.keys.toList()) {
      await close(terminalId);
    }
  }

  @override
  Future<TerminalId> open({
    required TerminalPlace place,
    required TerminalSize size,
  }) async {
    final TerminalId terminalId = await _terminals.open(
      place: place,
      size: size,
    );
    _openTerminals[terminalId] = WatchedTerminal(place: place);
    return terminalId;
  }

  @override
  Future<RunnerTerminal> readNewerThan({
    required TerminalId terminalId,
    required int seenVersion,
  }) {
    return _terminals.readNewerThan(
      terminalId: terminalId,
      seenVersion: seenVersion,
    );
  }

  @override
  Future<void> type({
    required TerminalId terminalId,
    required String keys,
  }) async {
    await _terminals.type(terminalId: terminalId, keys: keys);
    _openTerminals[terminalId]!.typedKeys += keys;
  }

  @override
  Future<void> resize({
    required TerminalId terminalId,
    required TerminalSize size,
  }) {
    return _terminals.resize(terminalId: terminalId, size: size);
  }

  @override
  Future<void> close(TerminalId terminalId) async {
    await _terminals.close(terminalId);
    _openTerminals.remove(terminalId);
  }
}
