import 'package:flutter/material.dart';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_item_lookup.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/screens/shared/status_labels.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_density.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/status_label.dart';

const String _deletedText = 'Deleted';

StatusLabel? describeItemState(AgonItem item, AppDependencies dependencies) {
  try {
    findAgonItem(kind: item.kind, id: item.id, dependencies: dependencies);
  } on RecordNotFound {
    return const StatusLabel(text: _deletedText, tone: StatusTone.muted);
  }

  switch (item.kind) {
    case AgonItemKind.task:
      return buildTaskStatusLabel(_findTask(item, dependencies).status);
    case AgonItemKind.job:
      return buildJobLastRunLabel(_findTask(item, dependencies).status);
    case AgonItemKind.project:
    case AgonItemKind.workflow:
    case AgonItemKind.skill:
    case AgonItemKind.rule:
      return null;
  }
}

Task _findTask(AgonItem item, AppDependencies dependencies) {
  return dependencies.taskRepository.findTask(TaskId(item.id));
}

class AgonItemCard extends StatelessWidget {
  const AgonItemCard({
    required this.item,
    required this.state,
    required this.onOpened,
    super.key,
  });

  final AgonItem item;
  final StatusLabel? state;
  final VoidCallback onOpened;

  @override
  Widget build(BuildContext context) {
    final StatusLabel? shownState = state;
    final BorderRadius corners = BorderRadius.circular(AppRadii.control);

    return ConstrainedBox(
      constraints: BoxConstraints(
        maxWidth: AppSizes.measure,
        minHeight: AppSizes.controlHeightFor(LayoutDensity.of(context)),
      ),
      child: Material(
        color: context.colors.raised,
        shape: RoundedRectangleBorder(
          borderRadius: corners,
          side: BorderSide(color: context.colors.line),
        ),
        child: InkWell(
          onTap: onOpened,
          borderRadius: corners,
          mouseCursor: WidgetStateMouseCursor.clickable,
          child: Padding(
            padding: const EdgeInsets.symmetric(
              horizontal: AppSpacing.space3,
              vertical: AppSpacing.space2,
            ),
            child: Row(
              spacing: AppSpacing.space2,
              children: <Widget>[
                AppIcon(
                  item.kind.section.icon,
                  size: AppIconSize.small,
                  color: context.colors.inkMuted,
                ),
                Expanded(
                  child: Text(item.title, style: context.textStyles.body),
                ),
                ?shownState,
              ],
            ),
          ),
        ),
      ),
    );
  }
}
