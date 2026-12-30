import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/terminal_repository.dart';

const TerminalId recordedTerminalId = TerminalId('recorded-terminal');

final class RecordingTerminals implements TerminalRepository {
  RecordingTerminals({required this.shown});

  final RunnerTerminal shown;
  final List<String> typed = <String>[];
  final List<TerminalSize> sizes = <TerminalSize>[];
  final List<TerminalPlace> places = <TerminalPlace>[];
  final List<TerminalId> closed = <TerminalId>[];

  @override
  Future<TerminalId> open({
    required TerminalPlace place,
    required TerminalSize size,
  }) async {
    places.add(place);
    sizes.add(size);
    return recordedTerminalId;
  }

  @override
  Future<RunnerTerminal> readNewerThan({
    required TerminalId terminalId,
    required int seenVersion,
  }) async {
    return shown;
  }

  @override
  Future<void> type({
    required TerminalId terminalId,
    required String keys,
  }) async {
    typed.add(keys);
  }

  @override
  Future<void> resize({
    required TerminalId terminalId,
    required TerminalSize size,
  }) async {
    sizes.add(size);
  }

  @override
  Future<void> close(TerminalId terminalId) async {
    closed.add(terminalId);
  }
}

final class RefusingTerminals implements TerminalRepository {
  const RefusingTerminals({required this.reason});

  final String reason;

  @override
  Future<TerminalId> open({
    required TerminalPlace place,
    required TerminalSize size,
  }) async {
    throw PeopleFacingRefusal(reason);
  }

  @override
  Object? noSuchMethod(Invocation invocation) {
    throw StateError('a refused terminal was used');
  }
}
