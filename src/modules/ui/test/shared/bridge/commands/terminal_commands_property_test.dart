import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/terminal_commands.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';

import '../../../support/random_terminals.dart';
import '../support/hostile_texts.dart';
import '../support/terminal_command_shapes.dart';
import 'support/command_reply_properties.dart';
import 'support/modelled_command_properties.dart';

const int _largestVersion = 1 << 20;

const List<ModelledCommandRow> _rows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'open_terminal_command',
    commandName: 'open_terminal',
    build: _buildOpenTerminal,
  ),
  ModelledCommandRow(
    typeName: 'open_task_terminal_command',
    commandName: 'open_task_terminal',
    build: _buildOpenTaskTerminal,
  ),
  ModelledCommandRow(
    typeName: 'read_terminal_command',
    commandName: 'read_terminal',
    build: _buildReadTerminal,
  ),
  ModelledCommandRow(
    typeName: 'type_terminal_command',
    commandName: 'type_terminal',
    build: _buildTypeTerminal,
  ),
  ModelledCommandRow(
    typeName: 'resize_terminal_command',
    commandName: 'resize_terminal',
    build: _buildResizeTerminal,
  ),
  ModelledCommandRow(
    typeName: 'close_terminal_command',
    commandName: 'close_terminal',
    build: _buildCloseTerminal,
  ),
];

void main() {
  testModelledCommandRows(_rows, 66900);
  testCommandReplyRows(_rows.sublist(0, 2), 66980);
  testObjectReplyRows(const <ReplyRow>[
    ReplyRow(
      typeName: 'read_terminal_command',
      commandName: 'read_terminal',
      buildObjectJson: randomTerminalJson,
      requiredFields: <String>['lines', 'cursor', 'version', 'is_open'],
    ),
  ], 67000);
}

JsonObject _describeSize(TerminalSize size) {
  return <String, Object?>{'columns': size.columns, 'rows': size.rows};
}

ModelledCommand _buildOpenTerminal(Random random) {
  final DeviceId runnerId = DeviceId(randomHostileText(random));
  final TerminalSize size = randomTerminalSize(random);
  final OpenTerminalCommand command = OpenTerminalCommand(
    runnerId: runnerId,
    size: size,
  );
  return (
    command: command,
    givenFields: <Object?>[runnerId, size],
    keptFields: <Object?>[command.runnerId, command.size],
    expectedArguments: <String, Object?>{
      'runner_id': runnerId.value,
      ..._describeSize(size),
    },
  );
}

ModelledCommand _buildOpenTaskTerminal(Random random) {
  final DeviceId runnerId = DeviceId(randomHostileText(random));
  final RunId runId = RunId(randomHostileText(random));
  final TerminalSize size = randomTerminalSize(random);
  final OpenTaskTerminalCommand command = OpenTaskTerminalCommand(
    runnerId: runnerId,
    runId: runId,
    size: size,
  );
  return (
    command: command,
    givenFields: <Object?>[runnerId, runId, size],
    keptFields: <Object?>[command.runnerId, command.runId, command.size],
    expectedArguments: <String, Object?>{
      'runner_id': runnerId.value,
      'run_id': runId.value,
      ..._describeSize(size),
    },
  );
}

ModelledCommand _buildReadTerminal(Random random) {
  final TerminalId terminalId = TerminalId(randomHostileText(random));
  final int seenVersion = random.nextInt(_largestVersion);
  final ReadTerminalCommand command = ReadTerminalCommand(
    terminalId: terminalId,
    seenVersion: seenVersion,
  );
  return (
    command: command,
    givenFields: <Object?>[terminalId, seenVersion],
    keptFields: <Object?>[command.terminalId, command.seenVersion],
    expectedArguments: <String, Object?>{
      'terminal_id': terminalId.value,
      'seen_version': seenVersion,
    },
  );
}

ModelledCommand _buildTypeTerminal(Random random) {
  final TerminalId terminalId = TerminalId(randomHostileText(random));
  final String keys = randomHostileText(random);
  final TypeTerminalCommand command = TypeTerminalCommand(
    terminalId: terminalId,
    keys: keys,
  );
  return (
    command: command,
    givenFields: <Object?>[terminalId, keys],
    keptFields: <Object?>[command.terminalId, command.keys],
    expectedArguments: <String, Object?>{
      'terminal_id': terminalId.value,
      'keys': keys,
    },
  );
}

ModelledCommand _buildResizeTerminal(Random random) {
  final TerminalId terminalId = TerminalId(randomHostileText(random));
  final TerminalSize size = randomTerminalSize(random);
  final ResizeTerminalCommand command = ResizeTerminalCommand(
    terminalId: terminalId,
    size: size,
  );
  return (
    command: command,
    givenFields: <Object?>[terminalId, size],
    keptFields: <Object?>[command.terminalId, command.size],
    expectedArguments: <String, Object?>{
      'terminal_id': terminalId.value,
      ..._describeSize(size),
    },
  );
}

ModelledCommand _buildCloseTerminal(Random random) {
  final TerminalId terminalId = TerminalId(randomHostileText(random));
  final CloseTerminalCommand command = CloseTerminalCommand(
    terminalId: terminalId,
  );
  return (
    command: command,
    givenFields: <Object?>[terminalId],
    keptFields: <Object?>[command.terminalId],
    expectedArguments: <String, Object?>{'terminal_id': terminalId.value},
  );
}
