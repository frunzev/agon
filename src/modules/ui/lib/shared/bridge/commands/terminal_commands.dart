import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/terminal_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';

const String _runnerIdField = 'runner_id';
const String _terminalIdField = 'terminal_id';

JsonObject _encodeSize(TerminalSize size) {
  return <String, Object?>{'columns': size.columns, 'rows': size.rows};
}

final class OpenTerminalCommand implements NodeCommand<TerminalId> {
  const OpenTerminalCommand({required this.runnerId, required this.size});

  final DeviceId runnerId;
  final TerminalSize size;

  @override
  String get name => 'open_terminal';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      _runnerIdField: runnerId.value,
      ..._encodeSize(size),
    };
  }

  @override
  TerminalId decodeReply(Object? okValue) {
    return decodeOpenedTerminal(okValue);
  }
}

final class OpenTaskTerminalCommand implements NodeCommand<TerminalId> {
  const OpenTaskTerminalCommand({
    required this.runnerId,
    required this.runId,
    required this.size,
  });

  final DeviceId runnerId;
  final RunId runId;
  final TerminalSize size;

  @override
  String get name => 'open_task_terminal';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      _runnerIdField: runnerId.value,
      'run_id': runId.value,
      ..._encodeSize(size),
    };
  }

  @override
  TerminalId decodeReply(Object? okValue) {
    return decodeOpenedTerminal(okValue);
  }
}

final class ReadTerminalCommand implements NodeCommand<RunnerTerminal> {
  const ReadTerminalCommand({
    required this.terminalId,
    required this.seenVersion,
  });

  final TerminalId terminalId;
  final int seenVersion;

  @override
  String get name => 'read_terminal';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      _terminalIdField: terminalId.value,
      'seen_version': seenVersion,
    };
  }

  @override
  RunnerTerminal decodeReply(Object? okValue) {
    return decodeRunnerTerminal(okValue);
  }
}

final class TypeTerminalCommand implements NodeCommand<void> {
  const TypeTerminalCommand({required this.terminalId, required this.keys});

  final TerminalId terminalId;
  final String keys;

  @override
  String get name => 'type_terminal';

  @override
  JsonObject get arguments {
    return <String, Object?>{_terminalIdField: terminalId.value, 'keys': keys};
  }

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}

final class ResizeTerminalCommand implements NodeCommand<void> {
  const ResizeTerminalCommand({required this.terminalId, required this.size});

  final TerminalId terminalId;
  final TerminalSize size;

  @override
  String get name => 'resize_terminal';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      _terminalIdField: terminalId.value,
      ..._encodeSize(size),
    };
  }

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}

final class CloseTerminalCommand implements NodeCommand<void> {
  const CloseTerminalCommand({required this.terminalId});

  final TerminalId terminalId;

  @override
  String get name => 'close_terminal';

  @override
  JsonObject get arguments {
    return <String, Object?>{_terminalIdField: terminalId.value};
  }

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}
