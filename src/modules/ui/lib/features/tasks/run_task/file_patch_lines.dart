import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:agent_orchestration/shared/data/rules/document_line_diff.dart';

typedef NumberedDiffLine = ({int? number, DiffLine line});

const String _addedSign = '+';
const String _removedSign = '-';
const String _missingLineBreakSign = r'\';
final RegExp _hunkStart = RegExp(
  r'^@@ -(?<old>\d+)(?:,\d+)? \+(?<new>\d+)(?:,\d+)? @@',
);

List<NumberedDiffLine> readPatchLines(String patch) {
  final List<NumberedDiffLine> lines = <NumberedDiffLine>[];
  int oldNumber = 0;
  int newNumber = 0;

  for (final String patchLine in readDocumentLines(patch)) {
    final RegExpMatch? hunk = _hunkStart.firstMatch(patchLine);
    if (hunk != null) {
      oldNumber = int.parse(hunk.namedGroup('old')!);
      newNumber = int.parse(hunk.namedGroup('new')!);
      continue;
    }
    if (patchLine.startsWith(_missingLineBreakSign)) {
      continue;
    }

    final DiffLineChange change = _readChange(patchLine);
    final bool isRemoved = change == DiffLineChange.removed;
    final String text = patchLine.isEmpty ? '' : patchLine.substring(1);
    lines.add((
      number: isRemoved ? oldNumber : newNumber,
      line: DiffLine(change: change, text: text),
    ));
    if (change != DiffLineChange.added) {
      oldNumber += 1;
    }
    if (!isRemoved) {
      newNumber += 1;
    }
  }
  return lines;
}

DiffLineChange _readChange(String patchLine) {
  if (patchLine.startsWith(_addedSign)) {
    return DiffLineChange.added;
  }
  if (patchLine.startsWith(_removedSign)) {
    return DiffLineChange.removed;
  }
  return DiffLineChange.unchanged;
}
