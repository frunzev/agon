import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/parts/status_labels.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/material.dart';

const String _missingText = 'Not in this workspace';
const String _questionText = 'Answer';
const String _notStartedText = 'Not started';

StatusLabel? describeItemState(AgonItem item, AppDependencies dependencies) {
  if (isAgonItemMissing(item, dependencies)) {
    return const StatusLabel(text: _missingText, tone: StatusTone.muted);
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
  final Run? latestRun = dependencies.taskRepository
      .listRuns(task.id)
      .firstOrNull;
  if (_hasOpenQuestion(latestRun, dependencies)) {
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
  if (task.status == TaskStatus.running && _waitsForRunner(latestRun)) {
    return const StatusLabel(
      text: waitingForRunnerText,
      tone: StatusTone.attention,
      icon: AppIconKind.clock,
    );
  }
  return buildTaskStatusLabel(task.status);
}

bool _waitsForRunner(Run? latestRun) {
  return latestRun == null || isWaitingForRunner(latestRun);
}

bool _hasOpenQuestion(Run? latestRun, AppDependencies dependencies) {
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
