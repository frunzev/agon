import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/code_block.dart';

const String copyCodeLabel = 'Copy';
const double _numberColumnWidth = 32;

final class SnippetLine {
  const SnippetLine({
    required this.number,
    required this.change,
    required this.spans,
  });

  final int? number;
  final LineChange change;
  final List<InlineSpan> spans;
}

class CodeSnippet extends StatelessWidget {
  const CodeSnippet({
    required this.name,
    required this.lines,
    required this.copiedText,
    this.addedCount = 0,
    this.removedCount = 0,
    super.key,
  });

  final String name;
  final List<SnippetLine> lines;
  final String copiedText;
  final int addedCount;
  final int removedCount;

  @override
  Widget build(BuildContext context) {
    final AppColors colors = context.colors;
    return Container(
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(
        color: colors.raised,
        border: Border.all(color: colors.line),
        borderRadius: BorderRadius.circular(AppRadii.panel),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[_buildHead(context), _buildLines(context)],
      ),
    );
  }

  Widget _buildHead(BuildContext context) {
    final AppColors colors = context.colors;
    return Container(
      constraints: const BoxConstraints(
        minHeight: AppSizes.controlHeightCompact,
      ),
      padding: const EdgeInsets.only(
        left: AppSpacing.space4,
        right: AppSpacing.space1,
      ),
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: colors.line)),
      ),
      child: Row(
        spacing: AppSpacing.space2,
        children: <Widget>[
          const AppIcon(AppIconKind.file, size: AppIconSize.small),
          Expanded(child: _buildNameAndCounts(context)),
          AppButton.quiet(label: copyCodeLabel, onPressed: _copy),
        ],
      ),
    );
  }

  Widget _buildNameAndCounts(BuildContext context) {
    final AppColors colors = context.colors;
    final TextStyle style = context.textStyles.small.merge(
      AppTextStyles.monospace,
    );
    return Row(
      spacing: AppSpacing.space2,
      children: <Widget>[
        Flexible(
          child: Text(
            name,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: style,
          ),
        ),
        if (addedCount > 0)
          Text(
            '+$addedCount',
            style: style.copyWith(color: colors.codeString),
          ),
        if (removedCount > 0)
          Text('−$removedCount', style: style.copyWith(color: colors.danger)),
      ],
    );
  }

  Widget _buildLines(BuildContext context) {
    final bool hasNumbers = lines.any(
      (SnippetLine line) => line.number != null,
    );
    return ConstrainedBox(
      constraints: const BoxConstraints(maxHeight: AppSizes.logMaximumHeight),
      child: SingleChildScrollView(
        primary: false,
        padding: const EdgeInsets.symmetric(vertical: AppSpacing.space3),
        child: ScrollingCodeLines(
          lines: <Widget>[
            for (final SnippetLine line in lines)
              Container(
                color: line.change.backgroundIn(context.colors),
                padding: const EdgeInsets.symmetric(
                  horizontal: AppSpacing.space4,
                ),
                child: Row(
                  children: <Widget>[
                    if (hasNumbers) _buildNumber(context, line.number),
                    Text(line.change.marker),
                    Text.rich(TextSpan(children: line.spans)),
                  ],
                ),
              ),
          ],
        ),
      ),
    );
  }

  Widget _buildNumber(BuildContext context, int? number) {
    return Container(
      width: _numberColumnWidth,
      padding: const EdgeInsets.only(right: AppSpacing.space3),
      child: Text(
        '${number ?? ''}',
        textAlign: TextAlign.end,
        style: TextStyle(color: context.colors.inkMuted),
      ),
    );
  }

  void _copy() {
    unawaited(Clipboard.setData(ClipboardData(text: copiedText)));
  }
}
