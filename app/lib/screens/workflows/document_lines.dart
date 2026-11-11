import 'package:agent_orchestration/data/models/diff_line.dart';
import 'package:agent_orchestration/data/rules/document_line_diff.dart';
import 'package:agent_orchestration/widgets/code_block.dart';

const int diffMarkerWidth = 2;

List<CodeBlockLine> splitDocumentLines(String document) {
  return <CodeBlockLine>[
    for (final String line in readDocumentLines(document)) CodeBlockLine(line),
  ];
}

CodeBlockLine _markDiffLine(DiffLine line) {
  return switch (line.change) {
    DiffLineChange.unchanged => CodeBlockLine(
      '${LineChange.unchanged.marker}${line.text}',
    ),
    DiffLineChange.added => CodeBlockLine.added(
      '${LineChange.added.marker}${line.text}',
    ),
    DiffLineChange.removed => CodeBlockLine.removed(
      '${LineChange.removed.marker}${line.text}',
    ),
  };
}

List<CodeBlockLine> markDiffLines(List<DiffLine> lines) {
  return <CodeBlockLine>[
    for (final DiffLine line in lines) _markDiffLine(line),
  ];
}

List<CodeBlockLine> diffDocumentLines(String before, String after) {
  return markDiffLines(compareDocumentLines(before, after));
}
