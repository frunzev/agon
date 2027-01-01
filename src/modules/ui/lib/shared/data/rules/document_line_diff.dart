import 'dart:math';

import 'package:agent_orchestration/shared/data/models/diff_line.dart';

const String _lineBreak = '\n';
const int shownLinesAroundChange = 3;
const int mostComparedLinePairs = 4000000;

List<String> readDocumentLines(String document) {
  final List<String> lines = document.split(_lineBreak);
  if (lines.isNotEmpty && lines.last.isEmpty) {
    lines.removeLast();
  }
  return lines;
}

int _countEqualStart(List<String> before, List<String> after) {
  final int shorter = min(before.length, after.length);
  int count = 0;
  while (count < shorter && before[count] == after[count]) {
    count += 1;
  }
  return count;
}

List<DiffLine> _mark(DiffLineChange change, Iterable<String> lines) {
  return <DiffLine>[
    for (final String line in lines) DiffLine(change: change, text: line),
  ];
}

List<DiffLine> compareDocumentLines(String before, String after) {
  final List<String> beforeLines = readDocumentLines(before);
  final List<String> afterLines = readDocumentLines(after);
  final int start = _countEqualStart(beforeLines, afterLines);
  final List<String> beforeRest = beforeLines.sublist(start);
  final List<String> afterRest = afterLines.sublist(start);

  return <DiffLine>[
    ..._mark(DiffLineChange.unchanged, beforeLines.take(start)),
    if (_fitsTheTable(beforeRest, afterRest))
      ..._compareWithTable(beforeRest, afterRest)
    else
      ..._compareWithoutEqualEnd(beforeRest, afterRest),
  ];
}

bool _fitsTheTable(List<String> before, List<String> after) {
  return before.length * after.length <= mostComparedLinePairs;
}

List<DiffLine> _compareWithoutEqualEnd(
  List<String> before,
  List<String> after,
) {
  final int end = _countEqualStart(
    before.reversed.toList(),
    after.reversed.toList(),
  );
  final List<String> beforeRest = before.sublist(0, before.length - end);
  final List<String> afterRest = after.sublist(0, after.length - end);

  return <DiffLine>[
    if (_fitsTheTable(beforeRest, afterRest))
      ..._compareWithTable(beforeRest, afterRest)
    else ...<DiffLine>[
      ..._mark(DiffLineChange.removed, beforeRest),
      ..._mark(DiffLineChange.added, afterRest),
    ],
    ..._mark(DiffLineChange.unchanged, before.skip(before.length - end)),
  ];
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

List<DiffLine> _compareWithTable(
  List<String> beforeLines,
  List<String> afterLines,
) {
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
  return <DiffLine>[
    ...lines,
    ..._mark(DiffLineChange.removed, beforeLines.skip(row)),
    ..._mark(DiffLineChange.added, afterLines.skip(column)),
  ];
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
