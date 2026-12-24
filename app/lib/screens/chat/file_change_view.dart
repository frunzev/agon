import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/diff_line.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/data/rules/document_line_diff.dart';
import 'package:agent_orchestration/presentation/file_change_text.dart';
import 'package:agent_orchestration/screens/files/file_kinds.dart';
import 'package:agent_orchestration/screens/files/highlighted_spans.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/code_block.dart';
import 'package:agent_orchestration/widgets/code_snippet.dart';

LineChange _showDiffChange(DiffLineChange change) {
  return switch (change) {
    DiffLineChange.unchanged => LineChange.unchanged,
    DiffLineChange.added => LineChange.added,
    DiffLineChange.removed => LineChange.removed,
  };
}

class FileChangeView extends StatelessWidget {
  const FileChangeView({required this.change, super.key});

  final FileChange change;

  @override
  Widget build(BuildContext context) {
    final List<DiffLine> allLines = compareDocumentLines(
      change.oldText,
      change.newText,
    );
    final List<DiffLine> shownLines = keepLinesAroundChanges(allLines);
    final List<List<InlineSpan>> spansByLine = highlightLineSpans(
      lines: <String>[for (final DiffLine line in shownLines) line.text],
      language: findSyntaxLanguageFor(change.path),
      colors: context.colors,
    );
    final bool isNewFile = change.oldText.isEmpty;

    return Semantics(
      container: true,
      label: describeFileChange(change: change, lines: allLines),
      child: CodeSnippet(
        name: change.path,
        addedCount: countChangedLines(allLines, DiffLineChange.added),
        removedCount: countChangedLines(allLines, DiffLineChange.removed),
        copiedText: change.newText,
        lines: <SnippetLine>[
          for (int index = 0; index < shownLines.length; index += 1)
            SnippetLine(
              number: isNewFile ? index + 1 : null,
              change: _showDiffChange(shownLines[index].change),
              spans: spansByLine[index],
            ),
        ],
      ),
    );
  }
}
