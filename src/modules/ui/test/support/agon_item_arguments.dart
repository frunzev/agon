import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command_list.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';

const String agonItemDetails = 'Written down by Agon';
const String agonItemInstructions = 'Follow what Agon wrote';
const Scope _everywhere = Scope(
  workspaces: AllWorkspaces(),
  projects: AllProjects(),
);
final Schedule agonJobSchedule = DailySchedule(
  at: ScheduleTime(hour: 7, minute: 30),
);

String nameAgonItem(AgonItemKind kind, String title) {
  return switch (kind) {
    AgonItemKind.task || AgonItemKind.job || AgonItemKind.rule => title,
    AgonItemKind.project ||
    AgonItemKind.workflow ||
    AgonItemKind.skill => title.toLowerCase().replaceAll(' ', '-'),
  };
}

JsonObject describeOpenWorkspace(AppDependencies dependencies) {
  final WorkspaceRepository workspaces = dependencies.workspaceRepository;
  return <String, Object?>{
    'id': workspaces.currentWorkspace().id.value,
    'name': workspaces.currentWorkspace().name,
  };
}

String describeRepositoryOf(String projectName) {
  return 'github.com/acme/$projectName';
}

JsonObject buildAgonTask({
  required String title,
  required String projectId,
  required AppDependencies dependencies,
}) {
  return <String, Object?>{
    'workspace_id': dependencies.workspaceRepository
        .currentWorkspace()
        .id
        .value,
    'project_id': projectId,
    'title': title,
    'details': agonItemDetails,
    'doer': encodeTaskDoer(const OneAgentDoer(AgentKind.claudeCode)),
    'runs_on': encodeRunnerTarget(const AnyFreeRunner()),
    'agent_place': defaultAgentPlace.wireName,
    'skills': const <String>[],
    'uses_automatic_skills': true,
    'approval_policy': null,
  };
}

JsonObject buildAgonStep({required String id, required String name}) {
  return <String, Object?>{
    'id': id,
    'name': name,
    'step_kind': StepKind.agent.wireName,
    'kind': AgentKind.claudeCode.wireName,
    'task': agonItemDetails,
    'runs_on': encodeRunnerTarget(const AnyFreeRunner()),
    'skills': const <String>[],
    'uses_automatic_skills': true,
    'approval_policy': null,
    'position': const <String, Object?>{'horizontal': 0, 'vertical': 0},
  };
}

JsonObject buildAgonItemArguments({
  required AgonItemKind kind,
  required String title,
  required AppDependencies dependencies,
}) {
  final String name = nameAgonItem(kind, title);
  final String workspaceId = dependencies.workspaceRepository
      .currentWorkspace()
      .id
      .value;
  switch (kind) {
    case AgonItemKind.task:
      return <String, Object?>{
        'task': _buildTaskInFirstProject(name, dependencies),
        'start': TaskStart.later.wireName,
      };
    case AgonItemKind.job:
      return <String, Object?>{
        'task': _buildTaskInFirstProject(name, dependencies),
        'schedule': encodeSchedule(agonJobSchedule),
      };
    case AgonItemKind.project:
      return <String, Object?>{
        'workspace_id': workspaceId,
        'name': name,
        'repositories': <JsonObject>[
          Repository(
            address: describeRepositoryOf(name),
            defaultBranch: 'main',
            agentAccess: AgentAccess.pushAfterApproval,
          ).toJson(),
        ],
        'approval_policy': null,
      };
    case AgonItemKind.workflow:
      return <String, Object?>{
        'workspace_id': workspaceId,
        'name': name,
        'availability': encodeWorkspaceScope(const AllWorkspaces()),
        'agents': <JsonObject>[buildAgonStep(id: 'step-$name', name: 'build')],
        'connections': const <JsonObject>[],
      };
    case AgonItemKind.skill:
      return <String, Object?>{
        'workspace_id': workspaceId,
        'name': name,
        'summary': agonItemDetails,
        'instructions': agonItemInstructions,
        'scope': encodeScope(_everywhere),
        'usage': SkillUsage.automatic.wireName,
        'improvement': SkillImprovement.never.wireName,
      };
    case AgonItemKind.rule:
      return <String, Object?>{
        'workspace_id': workspaceId,
        'title': name,
        'details': agonItemDetails,
        'scope': encodeScope(_everywhere),
      };
  }
}

Future<AgonItem> saveAgonItem({
  required AgonItemKind kind,
  required String title,
  required AppDependencies dependencies,
}) async {
  final AgonCommand? command = agonCommands['create_${kind.wireName}'];
  if (command is! WriteItemCommand) {
    throw StateError('Agon cannot create a ${kind.wireName}');
  }

  final String id = await command.write(
    dependencies,
    buildAgonItemArguments(
      kind: kind,
      title: title,
      dependencies: dependencies,
    ),
  );
  return findAgonItem(kind: kind, id: id, dependencies: dependencies);
}

JsonObject _buildTaskInFirstProject(
  String title,
  AppDependencies dependencies,
) {
  final String projectId = dependencies.projectRepository
      .listProjects(dependencies.workspaceRepository.currentWorkspace().id)
      .first
      .id
      .value;
  return buildAgonTask(
    title: title,
    projectId: projectId,
    dependencies: dependencies,
  );
}
