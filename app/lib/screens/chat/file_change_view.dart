import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/diff_line.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/data/rules/document_line_diff.dart';
import 'package:agent_orchestration/screens/files/file_kinds.dart';
import 'package:agent_orchestration/screens/files/highlighted_spans.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/widgets/code_block.dart';

final TextStyle _pathStyle = AppTextStyles.small
    .merge(AppTextStyles.monospace)
    .copyWith(fontWeight: FontWeight.w700);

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
    final List<DiffLine> diffLines = compareDocumentLines(
      change.oldText,
      change.newText,
    );
    final List<List<InlineSpan>> spansByLine = highlightLineSpans(
      lines: <String>[for (final DiffLine line in diffLines) line.text],
      language: findSyntaxLanguageFor(change.path),
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(change.path, style: _pathStyle),
        const SizedBox(height: AppSpacing.space2),
        ConstrainedBox(
          constraints: const BoxConstraints(
            maxHeight: AppSizes.logMaximumHeight,
          ),
          child: DecoratedBox(
            decoration: codePanelDecoration,
            child: SingleChildScrollView(
              padding: const EdgeInsets.symmetric(vertical: AppSpacing.space3),
              child: DefaultTextStyle(
                style: AppTextStyles.code,
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: <Widget>[
                    for (int index = 0; index < diffLines.length; index += 1)
                      _buildDiffRow(
                        _showDiffChange(diffLines[index].change),
                        spansByLine[index],
                      ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildDiffRow(LineChange lineChange, List<InlineSpan> spans) {
    return ColoredBox(
      color: lineChange.background ?? AppColors.transparent,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: AppSpacing.space4),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(
              lineChange.marker,
              style: TextStyle(color: lineChange.markerColor),
            ),
            Expanded(child: Text.rich(TextSpan(children: spans))),
          ],
        ),
      ),
    );
  }
}
