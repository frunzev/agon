import 'package:agent_orchestration/features/tasks/api.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';

AgonItem findAgonItem({
  required AgonItemKind kind,
  required String id,
  required AppDependencies dependencies,
}) {
  final String title = switch (kind) {
    AgonItemKind.task ||
    AgonItemKind.job => dependencies.taskRepository.findTask(TaskId(id)).title,
    AgonItemKind.project =>
      dependencies.projectRepository.findProject(ProjectId(id)).name,
    AgonItemKind.workflow =>
      dependencies.workflowRepository.findWorkflow(WorkflowId(id)).name,
    AgonItemKind.skill =>
      dependencies.skillRepository.findSkill(SkillId(id)).name,
    AgonItemKind.rule =>
      dependencies.ruleRepository.findRule(RuleId(id)).title,
  };
  return AgonItem(kind: kind, id: id, title: title);
}

bool isAgonItemMissing(AgonItem item, AppDependencies dependencies) {
  try {
    findAgonItem(kind: item.kind, id: item.id, dependencies: dependencies);
  } on RecordNotFound {
    return true;
  }
  return false;
}

AppRoute findAgonItemPage({
  required AgonItem item,
  required AppDependencies dependencies,
}) {
  return switch (item.kind) {
    AgonItemKind.task => findTaskPage(
      task: dependencies.taskRepository.findTask(TaskId(item.id)),
      taskRepository: dependencies.taskRepository,
    ),
    AgonItemKind.job => JobDetailRoute(TaskId(item.id)),
    AgonItemKind.project => ProjectRoute(ProjectId(item.id)),
    AgonItemKind.workflow => WorkflowDetailRoute(WorkflowId(item.id)),
    AgonItemKind.skill => SkillDetailRoute(SkillId(item.id)),
    AgonItemKind.rule => RuleDetailRoute(RuleId(item.id)),
  };
}

void openAgonItem({
  required AgonItem item,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  final AppRoute page = findAgonItemPage(
    item: item,
    dependencies: dependencies,
  );
  navigation.openSection(SectionRoute(item.kind.section));
  navigation.openRoute(page);
}
