import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/widgets/blinking_cursor.dart';
import 'package:flutter/widgets.dart';

const String _lineBreak = '\n';
const String _measuredText = '0000000000';
const int _cursorColumns = 1;
const int fewestTerminalCells = 1;
const int mostTerminalCells = 1000;

TerminalSize fitTerminalSize({
  required Size area,
  required TextStyle style,
  required TextScaler textScaler,
}) {
  final TextPainter painter = TextPainter(
    text: TextSpan(text: _measuredText, style: style),
    textDirection: TextDirection.ltr,
    textScaler: textScaler,
  )..layout();
  final double columnWidth = painter.width / _measuredText.length;
  final double rowHeight = painter.height;
  painter.dispose();

  final int columns = area.width ~/ columnWidth - _cursorColumns;
  final int rows = area.height ~/ rowHeight;
  return TerminalSize(
    columns: columns.clamp(fewestTerminalCells, mostTerminalCells),
    rows: rows.clamp(fewestTerminalCells, mostTerminalCells),
  );
}

TextSpan buildTerminalText({
  required RunnerTerminal terminal,
  required TextStyle cursorStyle,
}) {
  final List<String> lines = List<String>.of(terminal.lines);
  if (!terminal.isOpen) {
    return TextSpan(text: lines.join(_lineBreak));
  }

  final TerminalCursor cursor = terminal.cursor;
  while (lines.length <= cursor.row) {
    lines.add('');
  }
  final String cursorLine = lines[cursor.row].padRight(cursor.textOffset);
  final String beforeCursor = <String>[
    ...lines.take(cursor.row),
    cursorLine.substring(0, cursor.textOffset),
  ].join(_lineBreak);
  final Characters rest = cursorLine.substring(cursor.textOffset).characters;
  final String afterCursor = <String>[
    rest.skip(1).toString(),
    ...lines.skip(cursor.row + 1),
  ].join(_lineBreak);

  return TextSpan(
    children: <InlineSpan>[
      TextSpan(text: beforeCursor),
      if (rest.isEmpty)
        const WidgetSpan(child: BlinkingCursor())
      else
        TextSpan(text: rest.first, style: cursorStyle),
      TextSpan(text: afterCursor),
    ],
  );
}
