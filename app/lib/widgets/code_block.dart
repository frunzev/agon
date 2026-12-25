import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

enum LineChange {
  unchanged(' '),
  added('+'),
  removed('-');

  LineChange(this.sign);

  final String sign;

  String get marker => '$sign ';

  Color backgroundIn(AppColors colors) {
    return switch (this) {
      LineChange.unchanged => AppColors.transparent,
      LineChange.added => colors.addedTint,
      LineChange.removed => colors.dangerTint,
    };
  }
}

final class CodeBlockLine {
  const CodeBlockLine(this.text) : change = LineChange.unchanged;

  const CodeBlockLine.added(this.text) : change = LineChange.added;

  const CodeBlockLine.removed(this.text) : change = LineChange.removed;

  final String text;
  final LineChange change;
}

BoxDecoration buildCodePanelDecoration(AppColors colors) {
  return BoxDecoration(
    color: colors.sunken,
    border: Border.all(color: colors.line),
    borderRadius: BorderRadius.circular(AppRadii.panel),
  );
}

class CodePanel extends StatelessWidget {
  const CodePanel({required this.lines, super.key});

  final List<Widget> lines;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(vertical: AppSpacing.space3),
      decoration: buildCodePanelDecoration(context.colors),
      child: ScrollingCodeLines(lines: lines),
    );
  }
}

class ScrollingCodeLines extends StatelessWidget {
  const ScrollingCodeLines({required this.lines, super.key});

  final List<Widget> lines;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildScrollingLines);
  }

  Widget _buildScrollingLines(BuildContext context, BoxConstraints limits) {
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: ConstrainedBox(
        constraints: BoxConstraints(minWidth: limits.maxWidth),
        child: IntrinsicWidth(
          child: DefaultTextStyle(
            style: context.textStyles.code,
            softWrap: false,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: lines,
            ),
          ),
        ),
      ),
    );
  }
}

class CodeBlock extends StatelessWidget {
  const CodeBlock({required this.lines, super.key});

  final List<CodeBlockLine> lines;

  @override
  Widget build(BuildContext context) {
    return CodePanel(
      lines: <Widget>[
        for (final CodeBlockLine line in lines)
          Container(
            color: line.change.backgroundIn(context.colors),
            padding: const EdgeInsets.symmetric(horizontal: AppSpacing.space4),
            child: Text(line.text),
          ),
      ],
    );
  }
}

class WrappedCodeBlock extends StatelessWidget {
  const WrappedCodeBlock({required this.text, super.key});

  final String text;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.symmetric(
        horizontal: AppSpacing.space4,
        vertical: AppSpacing.space3,
      ),
      decoration: buildCodePanelDecoration(context.colors),
      child: Text(text, style: context.textStyles.code),
    );
  }
}
