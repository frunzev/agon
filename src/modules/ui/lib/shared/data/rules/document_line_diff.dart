import 'dart:math';

import 'package:agent_orchestration/shared/data/models/diff_line.dart';

const String _lineBreak = '\n';
const int shownLinesAroundChange = 3;

List<String> readDocumentLines(String document) {
  final List<String> lines = document.split(_lineBreak);
  if (lines.isNotEmpty && lines.last.isEmpty) {
    lines.removeLast();
  }
  return lines;
}

List<List<int>> _measureCommonTails(List<String> before, List<String> after) {
  final List<List<int>> lengths = <List<int>>[
    for (int row = 0; row <= before.length; row += 1)
      List<int>.filled(after.length + 1, 0),
  ];

  for (int row = before.length - 1; row >= 0; row -= 1) {
    for (int column = after.length - 1; column >= 0; column -= 1) {
      if (before[row] == after[column]) {
        lengths[row][column] = lengths[row + 1][column + 1] + 1;
      } else {
        lengths[row][column] = max(
          lengths[row + 1][column],
          lengths[row][column + 1],
        );
      }
    }
  }
  return lengths;
}

List<DiffLine> compareDocumentLines(String before, String after) {
  final List<String> beforeLines = readDocumentLines(before);
  final List<String> afterLines = readDocumentLines(after);
  final List<List<int>> common = _measureCommonTails(beforeLines, afterLines);
  final List<DiffLine> lines = <DiffLine>[];
  int row = 0;
  int column = 0;

  while (row < beforeLines.length && column < afterLines.length) {
    if (beforeLines[row] == afterLines[column]) {
      lines.add(
        DiffLine(change: DiffLineChange.unchanged, text: beforeLines[row]),
      );
      row += 1;
      column += 1;
    } else if (common[row + 1][column] >= common[row][column + 1]) {
      lines.add(
        DiffLine(change: DiffLineChange.removed, text: beforeLines[row]),
      );
      row += 1;
    } else {
      lines.add(
        DiffLine(change: DiffLineChange.added, text: afterLines[column]),
      );
      column += 1;
    }
  }
  while (row < beforeLines.length) {
    lines.add(
      DiffLine(change: DiffLineChange.removed, text: beforeLines[row]),
    );
    row += 1;
  }
  while (column < afterLines.length) {
    lines.add(
      DiffLine(change: DiffLineChange.added, text: afterLines[column]),
    );
    column += 1;
  }

  return lines;
}

List<DiffLine> keepLinesAroundChanges(List<DiffLine> lines) {
  final Set<int> shownPositions = <int>{};
  for (int position = 0; position < lines.length; position += 1) {
    if (lines[position].change == DiffLineChange.unchanged) {
      continue;
    }
    final int last = position + shownLinesAroundChange;
    for (int near = position - shownLinesAroundChange; near <= last; near++) {
      shownPositions.add(near);
    }
  }
  return <DiffLine>[
    for (int position = 0; position < lines.length; position += 1)
      if (shownPositions.contains(position)) lines[position],
  ];
}
