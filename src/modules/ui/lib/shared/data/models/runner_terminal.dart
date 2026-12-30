import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter/foundation.dart';

@immutable
final class TerminalSize {
  const TerminalSize({required this.columns, required this.rows});

  final int columns;
  final int rows;

  @override
  bool operator ==(Object other) {
    return other is TerminalSize &&
        other.columns == columns &&
        other.rows == rows;
  }

  @override
  int get hashCode => Object.hash(columns, rows);
}

@immutable
final class TerminalPlace {
  const TerminalPlace.homeOf(this.runnerId) : runId = null;

  const TerminalPlace.taskFolder({
    required this.runnerId,
    required RunId this.runId,
  });

  final DeviceId runnerId;
  final RunId? runId;

  @override
  bool operator ==(Object other) {
    return other is TerminalPlace &&
        other.runnerId == runnerId &&
        other.runId == runId;
  }

  @override
  int get hashCode => Object.hash(runnerId, runId);
}

final class TerminalCursor {
  const TerminalCursor({required this.row, required this.textOffset});

  final int row;
  final int textOffset;
}

final class RunnerTerminal {
  RunnerTerminal({
    required List<String> lines,
    required this.cursor,
    required this.version,
    required this.isOpen,
    required this.problem,
  }) : lines = List<String>.unmodifiable(lines);

  final List<String> lines;
  final TerminalCursor cursor;
  final int version;
  final bool isOpen;
  final String? problem;
}
