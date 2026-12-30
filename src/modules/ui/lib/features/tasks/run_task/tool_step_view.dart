import 'package:agent_orchestration/features/tasks/run_task/tool_text_block.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/asked_commands.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/clickable.dart';
import 'package:agent_orchestration/shared/widgets/log_block.dart';
import 'package:flutter/widgets.dart';

const String _editedPrefix = 'Edited ';

AppIconKind chooseLogLineIcon(LogLine line) {
  if (line.isError) {
    return AppIconKind.alert;
  }
  if (line.text.startsWith(_editedPrefix)) {
    return AppIconKind.edit;
  }
  if (line.text.startsWith(ranCommandPrefix)) {
    return AppIconKind.terminal;
  }
  final bool isRefused =
      line.text.startsWith(deniedCommandPrefix) ||
      line.text.startsWith(neverAllowedCommandPrefix);
  if (isRefused) {
    return AppIconKind.offline;
  }
  return AppIconKind.check;
}

LineTone _chooseTone(LogLine line) {
  return line.isError ? LineTone.danger : LineTone.normal;
}

class ToolStepView extends StatefulWidget {
  const ToolStepView({
    required this.line,
    this.details = const <String>[],
    super.key,
  });

  final LogLine line;
  final List<String> details;

  @override
  State<ToolStepView> createState() => _ToolStepViewState();
}

class _ToolStepViewState extends State<ToolStepView> {
  bool _isUnfolded = false;

  @override
  Widget build(BuildContext context) {
    final Widget headline = _buildHeadline(context);
    if (widget.details.isEmpty) {
      return headline;
    }

    final LineTone tone = _chooseTone(widget.line);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AppSpacing.space2,
      children: <Widget>[
        Semantics(
          button: true,
          expanded: _isUnfolded,
          child: Clickable(onTap: _toggle, child: headline),
        ),
        if (_isUnfolded)
          for (final String detail in widget.details)
            ToolTextBlock(text: detail, tone: tone),
      ],
    );
  }

  Widget _buildHeadline(BuildContext context) {
    final LogLine line = widget.line;
    final Color color = line.isError
        ? context.colors.danger
        : context.colors.inkMuted;
    return ConstrainedBox(
      constraints: const BoxConstraints(minHeight: AppSpacing.space5),
      child: Row(
        spacing: AppSpacing.space2,
        children: <Widget>[
          AppIcon(
            chooseLogLineIcon(line),
            size: AppIconSize.menu,
            color: color,
          ),
          Expanded(
            child: Text(
              line.text,
              style: context.textStyles.small
                  .merge(AppTextStyles.monospace)
                  .copyWith(color: color),
            ),
          ),
          Text(
            formatClockTime(line.at),
            style: context.textStyles.caption
                .merge(AppTextStyles.monospace)
                .copyWith(color: color),
          ),
        ],
      ),
    );
  }

  void _toggle() {
    setState(() => _isUnfolded = !_isUnfolded);
  }
}
