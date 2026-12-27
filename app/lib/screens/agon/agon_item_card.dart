import 'package:flutter/material.dart';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_item_lookup.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/shared/status_labels.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/status_label.dart';

const String _deletedText = 'Deleted';
const String _questionText = 'Answer';
const String _notStartedText = 'Not started';

StatusLabel? describeItemState(AgonItem item, AppDependencies dependencies) {
  try {
    findAgonItem(kind: item.kind, id: item.id, dependencies: dependencies);
  } on RecordNotFound {
    return const StatusLabel(text: _deletedText, tone: StatusTone.muted);
  }

  switch (item.kind) {
    case AgonItemKind.task:
      return _describeTaskState(_findTask(item, dependencies), dependencies);
    case AgonItemKind.job:
      return buildJobLastRunLabel(_findTask(item, dependencies).status);
    case AgonItemKind.project:
    case AgonItemKind.workflow:
    case AgonItemKind.skill:
    case AgonItemKind.rule:
      return null;
  }
}

StatusLabel _describeTaskState(Task task, AppDependencies dependencies) {
  if (_hasOpenQuestion(task, dependencies)) {
    return const StatusLabel(
      text: _questionText,
      tone: StatusTone.attention,
      icon: AppIconKind.person,
    );
  }
  if (task.status == TaskStatus.toDo) {
    return const StatusLabel(
      text: _notStartedText,
      tone: StatusTone.muted,
      icon: AppIconKind.clock,
    );
  }
  return buildTaskStatusLabel(task.status);
}

bool _hasOpenQuestion(Task task, AppDependencies dependencies) {
  final Run? latestRun = dependencies.taskRepository
      .listRuns(task.id)
      .firstOrNull;
  if (latestRun == null) {
    return false;
  }
  final List<OpenPersonStep> openSteps = dependencies.personStepRepository
      .listOpenPersonSteps();
  return listQuestions(latestRun, openSteps).isNotEmpty;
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
      constraints: const BoxConstraints(
        maxWidth: AppSizes.measure,
        minHeight: AppSizes.controlHeightCompact,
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
                AppIcon(item.kind.section.icon, color: context.colors.ink),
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
