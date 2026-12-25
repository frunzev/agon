import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner_terminal.dart';

TerminalId decodeOpenedTerminal(Object? json) {
  final JsonObject fields = decodeObject(json);
  return TerminalId(readField(fields, 'terminal_id', decodeText));
}

RunnerTerminal decodeRunnerTerminal(Object? json) {
  final JsonObject fields = decodeObject(json);
  return RunnerTerminal(
    lines: readListField(fields, 'lines', decodeText),
    cursor: readField(fields, 'cursor', _decodeTerminalCursor),
    version: readField(fields, 'version', decodeCount),
    isOpen: readField(fields, 'is_open', decodeFlag),
    problem: readOptionalField(fields, 'problem', decodeText),
  );
}

TerminalCursor _decodeTerminalCursor(Object? json) {
  final JsonObject fields = decodeObject(json);
  return TerminalCursor(
    row: readField(fields, 'row', decodeCount),
    textOffset: readField(fields, 'text_offset', decodeCount),
  );
}
