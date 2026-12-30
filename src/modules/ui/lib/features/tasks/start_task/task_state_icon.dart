import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';

RowLead buildTaskStateIcon(ListedTask listed) {
  if (listed.question != null || listed.approval != null) {
    return const RowLead(
      icon: AppIconKind.person,
      tone: RowLeadTone.attention,
    );
  }
  if (listed.keptBranches.isNotEmpty) {
    return const RowLead(icon: AppIconKind.offline, tone: RowLeadTone.muted);
  }

  return buildTaskStatusIcon(listed.task.status);
}

RowLead buildTaskStatusIcon(TaskStatus status) {
  return switch (status) {
    TaskStatus.waitingForApproval => const RowLead(
      icon: AppIconKind.person,
      tone: RowLeadTone.attention,
    ),
    TaskStatus.failed => const RowLead(
      icon: AppIconKind.alert,
      tone: RowLeadTone.danger,
    ),
    TaskStatus.running => const RowLead(
      icon: AppIconKind.spinner,
      tone: RowLeadTone.active,
    ),
    TaskStatus.toDo => const RowLead(
      icon: AppIconKind.clock,
      tone: RowLeadTone.muted,
    ),
    TaskStatus.done => const RowLead(
      icon: AppIconKind.check,
      tone: RowLeadTone.muted,
    ),
  };
}
