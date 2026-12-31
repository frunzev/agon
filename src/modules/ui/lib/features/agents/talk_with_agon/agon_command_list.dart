import 'package:agent_orchestration/features/agents/talk_with_agon/agon_changes.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_desktop_steps.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_removing.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_writing.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_task_view.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';

const String draftWorkflowCommand = 'draft_workflow';
const String saveWorkflowCommand = 'save_workflow';

const String searchTasksCommand = 'search_tasks';
const String groupTasksByProjectCommand = 'group_tasks_by_project';

const LookUpCommand _lookUp = LookUpCommand();

const Map<String, AgonCommand> agonCommands = <String, AgonCommand>{
  'open': OpenItemCommand(),
  'open_section': OpenSectionCommand(),
  'open_workspace': OpenWorkspaceCommand(),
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
  'build_runner_image': ChangeCommand(AppSection.devices, buildRunnerImage),
  'list_devices': _lookUp,
  'agent_catalog': _lookUp,
  'check_local_folder': ChangeCommand.onComputer(
    AppSection.projects,
    checkLocalFolder,
  ),
  'create_local_folder': ChangeCommand.onComputer(
    AppSection.projects,
    createLocalFolder,
  ),
  'create_workspace': ChangeCommand(AppSection.settings, createWorkspace),
  'rename_workspace': ChangeCommand(AppSection.settings, renameWorkspace),
  'change_workspace_approval_policy': ChangeCommand(
    AppSection.settings,
    changeApprovalPolicy,
  ),
  'delete_workspace': ChangeCommand(AppSection.settings, deleteWorkspace),
  'create_project': WriteItemCommand(AgonItemKind.project, createProject),
  'update_project': WriteItemCommand(AgonItemKind.project, updateProject),
  'create_repository': WriteItemCommand(AgonItemKind.project, addRepository),
  'update_repository': WriteItemCommand(
    AgonItemKind.project,
    updateRepository,
  ),
  'remove_repository': WriteItemCommand(
    AgonItemKind.project,
    removeRepository,
  ),
  'delete_project': RemoveItemCommand(AgonItemKind.project, deleteProject),
  'create_task': WriteItemCommand(AgonItemKind.task, createTask),
  'update_task': WriteItemCommand(AgonItemKind.task, updateTask),
  'start_task': ChangeRunCommand(startTask),
  'delete_task': RemoveItemCommand(AgonItemKind.task, deleteTask),
  'create_job': WriteItemCommand(AgonItemKind.job, createJob),
  'update_job': WriteItemCommand(AgonItemKind.job, updateJob),
  'delete_job': RemoveItemCommand(AgonItemKind.job, deleteJob),
  'cancel_run': ChangeRunCommand(cancelRun),
  'retry_run': ChangeRunCommand(retryRun),
  'send_chat_message': MessageTaskAgentCommand(),
  'create_workflow': WriteItemCommand(AgonItemKind.workflow, createWorkflow),
  saveWorkflowCommand: WriteItemCommand(AgonItemKind.workflow, saveWorkflow),
  'discard_workflow_change': ChangeCommand(
    AppSection.workflows,
    discardWorkflowChange,
  ),
  'delete_workflow': RemoveItemCommand(AgonItemKind.workflow, deleteWorkflow),
  'create_skill': WriteItemCommand(AgonItemKind.skill, createSkill),
  'update_skill': WriteItemCommand(AgonItemKind.skill, updateSkill),
  'undo_skill_change': ChangeCommand(AppSection.skills, undoSkillChange),
  'delete_skill': RemoveItemCommand(AgonItemKind.skill, deleteSkill),
  'create_rule': WriteItemCommand(AgonItemKind.rule, createRule),
  'update_rule': WriteItemCommand(AgonItemKind.rule, updateRule),
  'set_rule_enabled': ChangeCommand(AppSection.rules, switchRule),
  'delete_rule': RemoveItemCommand(AgonItemKind.rule, deleteRule),
  'look_at_screen': LookAtScreenCommand(),
  'open_application': UseComputerCommand(readOpenApplication),
  'move_pointer': UseComputerCommand(readMovePointer),
  'click': UseComputerCommand(readClick),
  'scroll': UseComputerCommand(readScroll),
  'type_text': UseComputerCommand(readTypeText),
  'press_keys': UseComputerCommand(readPressKeys),
};
