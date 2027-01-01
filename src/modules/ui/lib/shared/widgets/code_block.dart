import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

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

BoxDecoration buildCodePanelDecoration(AppColors colors, {Color? fill}) {
  return BoxDecoration(
    color: fill ?? colors.sunken,
    border: Border.all(color: colors.line),
    borderRadius: BorderRadius.circular(AppRadii.panel),
  );
}

class CodePanel extends StatelessWidget {
  const CodePanel({required this.lines, super.key, this.fill});

  final List<Widget> lines;
  final Color? fill;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(vertical: AppSpacing.space3),
      decoration: buildCodePanelDecoration(context.colors, fill: fill),
      child: ScrollingCodeLines(style: context.textStyles.code, lines: lines),
    );
  }
}

class ScrollingCodeLines extends StatelessWidget {
  const ScrollingCodeLines({
    required this.style,
    required this.lines,
    super.key,
  });

  final TextStyle style;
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
            style: style,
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
  const CodeBlock({required this.lines, super.key, this.fill})
    : _isWrapped = false;

  const CodeBlock.wrapped({required this.lines, super.key, this.fill})
    : _isWrapped = true;

  final List<CodeBlockLine> lines;
  final Color? fill;
  final bool _isWrapped;

  @override
  Widget build(BuildContext context) {
    final List<Widget> shownLines = <Widget>[
      for (final CodeBlockLine line in lines)
        Container(
          color: line.change.backgroundIn(context.colors),
          padding: const EdgeInsets.symmetric(horizontal: AppSpacing.space4),
          child: Text(line.text),
        ),
    ];
    if (!_isWrapped) {
      return CodePanel(fill: fill, lines: shownLines);
    }
    return Container(
      padding: const EdgeInsets.symmetric(vertical: AppSpacing.space3),
      decoration: buildCodePanelDecoration(context.colors, fill: fill),
      child: DefaultTextStyle(
        style: context.textStyles.code,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: shownLines,
        ),
      ),
    );
  }
}

class WrappedCodeBlock extends StatelessWidget {
  const WrappedCodeBlock({required this.text, super.key, this.fill});

  final String text;
  final Color? fill;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.symmetric(
        horizontal: AppSpacing.space4,
        vertical: AppSpacing.space3,
      ),
      decoration: buildCodePanelDecoration(context.colors, fill: fill),
      child: Text(text, style: context.textStyles.code),
    );
  }
}
