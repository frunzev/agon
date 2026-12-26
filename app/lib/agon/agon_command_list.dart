import 'package:agent_orchestration/agon/agon_changes.dart';
import 'package:agent_orchestration/agon/agon_command.dart';
import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_item_removing.dart';
import 'package:agent_orchestration/agon/agon_item_writing.dart';
import 'package:agent_orchestration/agon/agon_task_view.dart';

const String draftWorkflowCommand = 'draft_workflow';
const String saveWorkflowCommand = 'save_workflow';

const String searchTasksCommand = 'search_tasks';
const String groupTasksByProjectCommand = 'group_tasks_by_project';

const LookUpCommand _lookUp = LookUpCommand();

const Map<String, AgonCommand> agonCommands = <String, AgonCommand>{
  'open': OpenItemCommand(),
  draftWorkflowCommand: DraftWorkflowCommand(),
  searchTasksCommand: ShowTasksCommand(readFoundTasks),
  groupTasksByProjectCommand: ShowTasksCommand(readTasksByProject),
  'list_workspaces': _lookUp,
  'list_projects': _lookUp,
  'list_tasks': _lookUp,
  'list_jobs': _lookUp,
  'list_runs': _lookUp,
  'show_run': _lookUp,
  'list_workflows': _lookUp,
  'list_skills': _lookUp,
  'list_rules': _lookUp,
  'list_runners': _lookUp,
  'build_runner_image': ChangeCommand(buildRunnerImage),
  'list_devices': _lookUp,
  'agent_catalog': _lookUp,
  'check_local_folder': ChangeCommand(checkLocalFolder),
  'create_local_folder': ChangeCommand(createLocalFolder),
  'create_workspace': ChangeCommand(createWorkspace),
  'change_workspace_approval_policy': ChangeCommand(changeApprovalPolicy),
  'delete_workspace': ChangeCommand(deleteWorkspace),
  'create_project': WriteItemCommand(AgonItemKind.project, createProject),
  'create_repository': WriteItemCommand(AgonItemKind.project, addRepository),
  'remove_repository': WriteItemCommand(
    AgonItemKind.project,
    removeRepository,
  ),
  'delete_project': RemoveItemCommand(AgonItemKind.project, deleteProject),
  'create_task': WriteItemCommand(AgonItemKind.task, createTask),
  'update_task': WriteItemCommand(AgonItemKind.task, updateTask),
  'start_task': StartRunCommand(startTask),
  'delete_task': RemoveItemCommand(AgonItemKind.task, deleteTask),
  'create_job': WriteItemCommand(AgonItemKind.job, createJob),
  'update_job': WriteItemCommand(AgonItemKind.job, updateJob),
  'delete_job': RemoveItemCommand(AgonItemKind.job, deleteJob),
  'cancel_run': ChangeCommand(cancelRun),
  'retry_run': StartRunCommand(retryRun),
  'send_chat_message': MessageTaskAgentCommand(),
  'create_workflow': WriteItemCommand(AgonItemKind.workflow, createWorkflow),
  saveWorkflowCommand: WriteItemCommand(AgonItemKind.workflow, saveWorkflow),
  'discard_workflow_change': ChangeCommand(discardWorkflowChange),
  'delete_workflow': RemoveItemCommand(AgonItemKind.workflow, deleteWorkflow),
  'create_skill': WriteItemCommand(AgonItemKind.skill, createSkill),
  'update_skill': WriteItemCommand(AgonItemKind.skill, updateSkill),
  'undo_skill_change': ChangeCommand(undoSkillChange),
  'delete_skill': RemoveItemCommand(AgonItemKind.skill, deleteSkill),
  'create_rule': WriteItemCommand(AgonItemKind.rule, createRule),
  'update_rule': WriteItemCommand(AgonItemKind.rule, updateRule),
  'set_rule_enabled': ChangeCommand(switchRule),
  'delete_rule': RemoveItemCommand(AgonItemKind.rule, deleteRule),
};
