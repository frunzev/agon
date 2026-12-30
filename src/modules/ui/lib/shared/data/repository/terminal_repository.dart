import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';

abstract interface class TerminalRepository {
  Future<TerminalId> open({
    required TerminalPlace place,
    required TerminalSize size,
  });

  Future<RunnerTerminal> readNewerThan({
    required TerminalId terminalId,
    required int seenVersion,
  });

  Future<void> type({required TerminalId terminalId, required String keys});

  Future<void> resize({
    required TerminalId terminalId,
    required TerminalSize size,
  });

  Future<void> close(TerminalId terminalId);
}
