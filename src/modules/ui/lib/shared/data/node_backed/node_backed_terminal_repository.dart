import 'package:agent_orchestration/shared/bridge/commands/terminal_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/data/node_backed/node_command_execution.dart';
import 'package:agent_orchestration/shared/data/repository/terminal_repository.dart';

final class NodeBackedTerminalRepository implements TerminalRepository {
  const NodeBackedTerminalRepository({required this.channel});

  final NodeCommandChannel channel;

  @override
  Future<TerminalId> open({
    required TerminalPlace place,
    required TerminalSize size,
  }) {
    final RunId? runId = place.runId;
    if (runId == null) {
      return executeNodeCommand(
        channel,
        OpenTerminalCommand(runnerId: place.runnerId, size: size),
      );
    }
    return executeNodeCommand(
      channel,
      OpenTaskTerminalCommand(
        runnerId: place.runnerId,
        runId: runId,
        size: size,
      ),
    );
  }

  @override
  Future<RunnerTerminal> readNewerThan({
    required TerminalId terminalId,
    required int seenVersion,
  }) {
    return executeNodeCommand(
      channel,
      ReadTerminalCommand(terminalId: terminalId, seenVersion: seenVersion),
    );
  }

  @override
  Future<void> type({required TerminalId terminalId, required String keys}) {
    return executeNodeCommand(
      channel,
      TypeTerminalCommand(terminalId: terminalId, keys: keys),
    );
  }

  @override
  Future<void> resize({
    required TerminalId terminalId,
    required TerminalSize size,
  }) {
    return executeNodeCommand(
      channel,
      ResizeTerminalCommand(terminalId: terminalId, size: size),
    );
  }

  @override
  Future<void> close(TerminalId terminalId) {
    return executeNodeCommand(
      channel,
      CloseTerminalCommand(terminalId: terminalId),
    );
  }
}
