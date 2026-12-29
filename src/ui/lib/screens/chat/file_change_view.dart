import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/diff_line.dart';
import 'package:agent_orchestration/data/rules/file_patch_lines.dart';
import 'package:agent_orchestration/data/rules/shown_file_change.dart';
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
  const FileChangeView({
    required this.change,
    required this.shownPath,
    required this.onFileOpened,
    super.key,
  });

  final ShownFileChange change;
  final String shownPath;
  final VoidCallback? onFileOpened;

  @override
  Widget build(BuildContext context) {
    final String description = describeFileChange(
      change: change,
      shownPath: shownPath,
    );
    final List<NumberedDiffLine> lines = change.lines;
    if (lines.isEmpty) {
      return Text(description, style: context.textStyles.smallMuted);
    }

    final List<List<InlineSpan>> spansByLine = highlightLineSpans(
      lines: <String>[
        for (final NumberedDiffLine numbered in lines) numbered.line.text,
      ],
      language: findSyntaxLanguageFor(shownPath),
      colors: context.colors,
    );
    return Semantics(
      container: true,
      label: description,
      child: CodeSnippet(
        name: shownPath,
        onNamePressed: onFileOpened,
        addedCount: change.addedCount,
        removedCount: change.removedCount,
        copiedText: change.writtenText,
        lines: <SnippetLine>[
          for (int index = 0; index < lines.length; index += 1)
            SnippetLine(
              number: lines[index].number,
              change: _showDiffChange(lines[index].line.change),
              spans: spansByLine[index],
            ),
        ],
      ),
    );
  }
}
