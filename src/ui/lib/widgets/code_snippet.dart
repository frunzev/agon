import 'dart:async';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/layout_density.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/change_counts.dart';
import 'package:agent_orchestration/widgets/clickable.dart';
import 'package:agent_orchestration/widgets/code_block.dart';
import 'package:agent_orchestration/widgets/forms/select_button_style.dart';
import 'package:agent_orchestration/widgets/forms/select_look.dart';
import 'package:agent_orchestration/widgets/headed_panel.dart';

const String copyCodeLabel = 'Copy';
const int _fewestNumberCharacters = 3;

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
    this.onNamePressed,
    super.key,
  });

  final String name;
  final List<SnippetLine> lines;
  final String copiedText;
  final int addedCount;
  final int removedCount;
  final VoidCallback? onNamePressed;

  @override
  Widget build(BuildContext context) {
    return HeadedPanel(
      icon: AppIconKind.file,
      title: _buildNameAndCounts(context),
      actions: <Widget>[
        TextButton(
          onPressed: _copy,
          style: buildSelectButtonStyle(
            context,
            look: SelectLook.quiet,
            restingFill: AppColors.transparent,
            restingText: context.colors.inkMuted,
          ),
          child: const Text(copyCodeLabel),
        ),
      ],
      body: _buildLines(context),
    );
  }

  Widget _buildNameAndCounts(BuildContext context) {
    return Row(
      spacing: AppSpacing.space2,
      children: <Widget>[
        Flexible(child: _buildName(context)),
        ChangeCounts(addedCount: addedCount, removedCount: removedCount),
      ],
    );
  }

  Widget _buildName(BuildContext context) {
    final Text nameText = Text(
      name,
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
      style: context.textStyles.small.merge(AppTextStyles.monospace),
    );
    if (onNamePressed == null) {
      return nameText;
    }
    return Semantics(
      link: true,
      child: Clickable(onTap: onNamePressed, child: nameText),
    );
  }

  Widget _buildLines(BuildContext context) {
    final int? numberWidth = _measureNumbers();
    return ConstrainedBox(
      constraints: const BoxConstraints(maxHeight: AppSizes.logMaximumHeight),
      child: SingleChildScrollView(
        primary: false,
        padding: const EdgeInsets.symmetric(vertical: AppSpacing.space3),
        child: ScrollingCodeLines(
          style: _buildCodeStyle(context),
          lines: <Widget>[
            for (final SnippetLine line in lines)
              Container(
                color: line.change.backgroundIn(context.colors),
                padding: const EdgeInsets.symmetric(
                  horizontal: AppSpacing.space4,
                ),
                child: _buildLine(context, line, numberWidth),
              ),
          ],
        ),
      ),
    );
  }

  TextStyle _buildCodeStyle(BuildContext context) {
    final LayoutDensity layoutDensity = LayoutDensity.of(context);
    return context.textStyles.code.copyWith(
      fontSize: layoutDensity.isTouch ? AppFontSizes.small : AppFontSizes.body,
      height: AppLineHeights.message,
    );
  }

  int? _measureNumbers() {
    int? widest;
    for (final SnippetLine line in lines) {
      final int? number = line.number;
      if (number != null) {
        widest = max(widest ?? _fewestNumberCharacters, '$number'.length);
      }
    }
    return widest;
  }

  Widget _buildLine(BuildContext context, SnippetLine line, int? numberWidth) {
    final TextStyle mutedStyle = TextStyle(color: context.colors.inkMuted);
    return Row(
      spacing: AppSpacing.space3,
      children: <Widget>[
        if (numberWidth != null)
          Text('${line.number ?? ''}'.padLeft(numberWidth), style: mutedStyle),
        Text(line.change.sign, style: mutedStyle),
        Text.rich(TextSpan(children: line.spans)),
      ],
    );
  }

  void _copy() {
    unawaited(Clipboard.setData(ClipboardData(text: copiedText)));
  }
}
