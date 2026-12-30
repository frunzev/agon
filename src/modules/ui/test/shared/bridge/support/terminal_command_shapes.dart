import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/commands/terminal_commands.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_terminals.dart';
import 'command_shape.dart';
import 'node_json_primitives.dart';
import 'random_typed_values.dart';

const int _largestVersion = 1 << 20;

const List<CommandShape> terminalCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'open_terminal',
    argumentFields: <String>{'runner_id', 'columns', 'rows'},
    buildCommand: _buildOpenTerminal,
    buildReplyJson: randomOpenedTerminalJson,
    encodeReply: _encodeOpenedTerminal,
  ),
  CommandShape(
    commandName: 'open_task_terminal',
    argumentFields: <String>{'runner_id', 'run_id', 'columns', 'rows'},
    buildCommand: _buildOpenTaskTerminal,
    buildReplyJson: randomOpenedTerminalJson,
    encodeReply: _encodeOpenedTerminal,
  ),
  CommandShape(
    commandName: 'read_terminal',
    argumentFields: <String>{'terminal_id', 'seen_version'},
    buildCommand: _buildReadTerminal,
    buildReplyJson: randomTerminalJson,
    encodeReply: encodeTerminalReply,
  ),
  CommandShape(
    commandName: 'type_terminal',
    argumentFields: <String>{'terminal_id', 'keys'},
    buildCommand: _buildTypeTerminal,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'resize_terminal',
    argumentFields: <String>{'terminal_id', 'columns', 'rows'},
    buildCommand: _buildResizeTerminal,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'close_terminal',
    argumentFields: <String>{'terminal_id'},
    buildCommand: _buildCloseTerminal,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
];

JsonObject randomOpenedTerminalJson(Random random) {
  return <String, Object?>{'terminal_id': randomUuidText(random)};
}

JsonObject randomTerminalJson(Random random) {
  return encodeTerminalReply(
    randomRunnerTerminal(random, isOpen: random.nextBool()),
  );
}

JsonObject encodeTerminalReply(Object? decodedReply) {
  final RunnerTerminal terminal = decodedReply! as RunnerTerminal;
  return <String, Object?>{
    'lines': terminal.lines,
    'cursor': <String, Object?>{
      'row': terminal.cursor.row,
      'text_offset': terminal.cursor.textOffset,
    },
    'version': terminal.version,
    'is_open': terminal.isOpen,
    'problem': terminal.problem,
  };
}

Object? _encodeOpenedTerminal(Object? decodedReply) {
  final TerminalId terminalId = decodedReply! as TerminalId;
  return <String, Object?>{'terminal_id': terminalId.value};
}

TerminalId _randomTerminalId(Random random) {
  return TerminalId(randomUuidText(random));
}

NodeCommand<Object?> _buildOpenTerminal(Random random) {
  return OpenTerminalCommand(
    runnerId: randomDeviceId(random),
    size: randomTerminalSize(random),
  );
}

NodeCommand<Object?> _buildOpenTaskTerminal(Random random) {
  return OpenTaskTerminalCommand(
    runnerId: randomDeviceId(random),
    runId: randomRunId(random),
    size: randomTerminalSize(random),
  );
}

NodeCommand<Object?> _buildReadTerminal(Random random) {
  return ReadTerminalCommand(
    terminalId: _randomTerminalId(random),
    seenVersion: random.nextInt(_largestVersion),
  );
}

NodeCommand<Object?> _buildTypeTerminal(Random random) {
  return TypeTerminalCommand(
    terminalId: _randomTerminalId(random),
    keys: randomText(random),
  );
}

NodeCommand<Object?> _buildResizeTerminal(Random random) {
  return ResizeTerminalCommand(
    terminalId: _randomTerminalId(random),
    size: randomTerminalSize(random),
  );
}

NodeCommand<Object?> _buildCloseTerminal(Random random) {
  return CloseTerminalCommand(terminalId: _randomTerminalId(random));
}
