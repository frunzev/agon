import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/commands/project_commands.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../support/hostile_texts.dart';
import '../support/random_catalog_json.dart';
import '../support/test_side_node_commands.dart';
import 'support/command_reply_properties.dart';
import 'support/list_reply_properties.dart';
import 'support/modelled_command_properties.dart';
import 'support/project_command_wire_models.dart';
import 'support/single_field_commands.dart';

const int _firstMemberSeed = 6060000;
const int _firstObjectReplySeed = 6061000;
const int _firstListReplySeed = 6062000;

const List<String> _projectFields = <String>[
  'id',
  'workspace_id',
  'name',
  'repositories',
];

const List<String> _repositoryFields = <String>[
  'address',
  'default_branch',
  'agent_access',
];

const List<ModelledCommandRow> _projectCommandRows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'list_projects_command',
    commandName: 'list_projects',
    build: _buildListProjects,
  ),
  ModelledCommandRow(
    typeName: 'create_project_command',
    commandName: 'create_project',
    build: _buildCreateProject,
  ),
  ModelledCommandRow(
    typeName: 'update_project_command',
    commandName: 'update_project',
    build: _buildUpdateProject,
  ),
  ModelledCommandRow(
    typeName: 'list_repositories_command',
    commandName: 'list_repositories',
    build: _buildListRepositories,
  ),
  ModelledCommandRow(
    typeName: 'create_repository_command',
    commandName: 'create_repository',
    build: _buildCreateRepository,
  ),
  ModelledCommandRow(
    typeName: 'remove_repository_command',
    commandName: 'remove_repository',
    build: _buildRemoveRepository,
  ),
  ModelledCommandRow(
    typeName: 'update_repository_command',
    commandName: 'update_repository',
    build: _buildUpdateRepository,
  ),
];

const List<ReplyRow> _objectReplyRows = <ReplyRow>[
  ReplyRow(
    typeName: 'create_project_command',
    commandName: 'create_project',
    buildObjectJson: randomProjectJson,
    requiredFields: _projectFields,
  ),
  ReplyRow(
    typeName: 'update_project_command',
    commandName: 'update_project',
    buildObjectJson: randomProjectJson,
    requiredFields: _projectFields,
  ),
  ReplyRow(
    typeName: 'create_repository_command',
    commandName: 'create_repository',
    buildObjectJson: randomRepositoryJson,
    requiredFields: _repositoryFields,
  ),
  ReplyRow(
    typeName: 'update_repository_command',
    commandName: 'update_repository',
    buildObjectJson: randomProjectJson,
    requiredFields: _projectFields,
  ),
];

const List<ReplyRow> _listReplyRows = <ReplyRow>[
  ReplyRow(
    typeName: 'list_projects_command',
    commandName: 'list_projects',
    buildObjectJson: randomProjectViewJson,
    requiredFields: <String>['project', 'task_count', 'running_task_count'],
  ),
  ReplyRow(
    typeName: 'list_repositories_command',
    commandName: 'list_repositories',
    buildObjectJson: randomRepositoryJson,
    requiredFields: _repositoryFields,
  ),
  ReplyRow(
    typeName: 'remove_repository_command',
    commandName: 'remove_repository',
    buildObjectJson: randomRepositoryJson,
    requiredFields: _repositoryFields,
  ),
];

void main() {
  testModelledCommandRows(_projectCommandRows, _firstMemberSeed);
  testObjectReplyRows(_objectReplyRows, _firstObjectReplySeed);
  testListReplyRows(_listReplyRows, _firstListReplySeed);
}

ModelledCommand _buildListProjects(Random random) {
  final WorkspaceId workspaceId = WorkspaceId(randomHostileText(random));
  return modelSingleFieldCommand<ListProjectsCommand, WorkspaceId>(
    wireField: 'workspace_id',
    wireText: workspaceId.value,
    givenField: workspaceId,
    construct: (WorkspaceId workspaceId) =>
        ListProjectsCommand(workspaceId: workspaceId),
    readField: (ListProjectsCommand command) => command.workspaceId,
  );
}

ModelledCommand _buildCreateProject(Random random) {
  final WorkspaceId workspaceId = WorkspaceId(randomHostileText(random));
  final String projectName = randomHostileText(random);
  final List<Repository> repositories = randomHostileRepositories(random);
  final ApprovalPolicy? approvalPolicy = randomChosenApprovalPolicy(random);
  final CreateProjectCommand command = CreateProjectCommand(
    workspaceId: workspaceId,
    projectName: projectName,
    repositories: repositories,
    approvalPolicy: approvalPolicy,
  );
  return (
    command: command,
    givenFields: <Object?>[
      workspaceId,
      projectName,
      approvalPolicy,
      repositories,
    ],
    keptFields: <Object?>[
      command.workspaceId,
      command.projectName,
      command.approvalPolicy,
      command.repositories,
    ],
    expectedArguments: <String, Object?>{
      'workspace_id': workspaceId.value,
      'name': projectName,
      'repositories': expectedRepositoriesJson(repositories),
      'approval_policy': expectedApprovalPolicyName(approvalPolicy),
    },
  );
}

ModelledCommand _buildUpdateProject(Random random) {
  final ProjectId projectId = ProjectId(randomHostileText(random));
  final String projectName = randomHostileText(random);
  final ApprovalPolicy? approvalPolicy = randomChosenApprovalPolicy(random);
  final UpdateProjectCommand command = UpdateProjectCommand(
    projectId: projectId,
    projectName: projectName,
    approvalPolicy: approvalPolicy,
  );
  return (
    command: command,
    givenFields: <Object?>[projectId, projectName, approvalPolicy],
    keptFields: <Object?>[
      command.projectId,
      command.projectName,
      command.approvalPolicy,
    ],
    expectedArguments: <String, Object?>{
      'project_id': projectId.value,
      'name': projectName,
      'approval_policy': expectedApprovalPolicyName(approvalPolicy),
    },
  );
}

ModelledCommand _buildListRepositories(Random random) {
  final ProjectId projectId = ProjectId(randomHostileText(random));
  return modelSingleFieldCommand<ListRepositoriesCommand, ProjectId>(
    wireField: 'project_id',
    wireText: projectId.value,
    givenField: projectId,
    construct: (ProjectId projectId) =>
        ListRepositoriesCommand(projectId: projectId),
    readField: (ListRepositoriesCommand command) => command.projectId,
  );
}

ModelledCommand _modelRepositoryCommand<Command extends NodeCommand<Object?>>(
  Random random, {
  required Command Function(ProjectId projectId, Repository repository)
  construct,
  required List<Object?> Function(Command command) listFields,
}) {
  final ProjectId projectId = ProjectId(randomHostileText(random));
  final Repository repository = randomHostileRepository(random);
  final Command command = construct(projectId, repository);
  return (
    command: command,
    givenFields: <Object?>[projectId, repository],
    keptFields: listFields(command),
    expectedArguments: <String, Object?>{
      'project_id': projectId.value,
      'repository': expectedRepositoryJson(repository),
    },
  );
}

ModelledCommand _buildCreateRepository(Random random) {
  return _modelRepositoryCommand<CreateRepositoryCommand>(
    random,
    construct: (ProjectId projectId, Repository repository) =>
        CreateRepositoryCommand(projectId: projectId, repository: repository),
    listFields: (CreateRepositoryCommand command) => <Object?>[
      command.projectId,
      command.repository,
    ],
  );
}

ModelledCommand _buildUpdateRepository(Random random) {
  return _modelRepositoryCommand<UpdateRepositoryCommand>(
    random,
    construct: (ProjectId projectId, Repository repository) =>
        UpdateRepositoryCommand(projectId: projectId, repository: repository),
    listFields: (UpdateRepositoryCommand command) => <Object?>[
      command.projectId,
      command.repository,
    ],
  );
}

ModelledCommand _buildRemoveRepository(Random random) {
  final ProjectId projectId = ProjectId(randomHostileText(random));
  final String address = randomHostileText(random);
  final RemoveRepositoryCommand command = RemoveRepositoryCommand(
    projectId: projectId,
    address: address,
  );
  return (
    command: command,
    givenFields: <Object?>[projectId, address],
    keptFields: <Object?>[command.projectId, command.address],
    expectedArguments: <String, Object?>{
      'project_id': projectId.value,
      'address': address,
    },
  );
}
