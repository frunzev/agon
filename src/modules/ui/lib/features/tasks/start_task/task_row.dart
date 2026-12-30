import 'package:agent_orchestration/features/tasks/start_task/task_state_icon.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';

const double _agentWidth = 176;
const double _projectWidth = 96;
const double _endWidth = 176;
const double _wideRowMinimumWidth = 670;
const double _narrowEndShare = 0.5;
const EdgeInsets _rowPadding = EdgeInsets.symmetric(
  horizontal: AppSpacing.space4,
  vertical: AppSpacing.space3,
);

class TaskRow extends StatelessWidget {
  const TaskRow({
    required this.listed,
    required this.line,
    required this.agent,
    required this.projectName,
    required this.end,
    required this.onOpened,
    super.key,
  });

  final ListedTask listed;
  final String line;
  final Widget? agent;
  final String projectName;
  final Widget end;
  final VoidCallback onOpened;

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: onOpened,
      mouseCursor: WidgetStateMouseCursor.clickable,
      child: Padding(
        padding: _rowPadding,
        child: DefaultTextStyle.merge(
          style: context.textStyles.smallMuted,
          child: LayoutBuilder(builder: _buildCells),
        ),
      ),
    );
  }

  Widget _buildCells(BuildContext context, BoxConstraints constraints) {
    final bool isWide = constraints.maxWidth >= _wideRowMinimumWidth;
    return Row(
      spacing: AppSpacing.space3,
      children: <Widget>[
        buildTaskStateIcon(listed),
        Expanded(child: _buildText(context)),
        if (isWide)
          ..._buildWideCells()
        else
          ConstrainedBox(
            constraints: BoxConstraints(
              maxWidth: constraints.maxWidth * _narrowEndShare,
            ),
            child: end,
          ),
      ],
    );
  }

  Widget _buildText(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AppSpacing.space1,
      children: <Widget>[
        Text(listed.task.title, style: context.textStyles.bodyBold),
        Text(line),
      ],
    );
  }

  List<Widget> _buildWideCells() {
    return <Widget>[
      SizedBox(width: _agentWidth, child: agent),
      SizedBox(
        width: _projectWidth,
        child: Text(projectName, maxLines: 1, overflow: TextOverflow.ellipsis),
      ),
      SizedBox(
        width: _endWidth,
        child: Align(alignment: Alignment.centerRight, child: end),
      ),
    ];
  }
}
