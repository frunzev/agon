import 'package:agent_orchestration/shared/content/highlighted_spans.dart';
import 'package:agent_orchestration/shared/content/syntax_languages.dart';
import 'package:agent_orchestration/shared/content/text_lines.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:flutter/widgets.dart';

class CodeView extends StatelessWidget {
  const CodeView({required this.text, required this.language, super.key});

  final String text;
  final SyntaxLanguage? language;

  @override
  Widget build(BuildContext context) {
    final List<String> lines = splitTextLines(text);
    final List<List<InlineSpan>> spansByLine = highlightLineSpans(
      lines: lines,
      language: language,
      colors: context.colors,
    );
    final int numberDigitCount = '${lines.length}'.length;

    return CodePanel(
      lines: <Widget>[
        for (int index = 0; index < lines.length; index += 1)
          _buildLine(
            context,
            '${index + 1}'.padLeft(numberDigitCount),
            spansByLine[index],
          ),
      ],
    );
  }

  Widget _buildLine(
    BuildContext context,
    String lineNumberText,
    List<InlineSpan> spans,
  ) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: AppSpacing.space4),
      child: Row(
        children: <Widget>[
          ConstrainedBox(
            constraints: const BoxConstraints(minWidth: AppSpacing.space6),
            child: Text(
              lineNumberText,
              textAlign: TextAlign.end,
              style: TextStyle(color: context.colors.inkMuted),
            ),
          ),
          const SizedBox(width: AppSpacing.space4),
          Text.rich(TextSpan(children: spans)),
        ],
      ),
    );
  }
}
