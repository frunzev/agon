import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/listed_tasks.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/message_suggestion.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';

const String _onlineRunnerDetail = 'Runner · online';
const String _offlineRunnerDetail = 'Runner · offline';

List<MessageSuggestion> listAgonMentions(AppDependencies dependencies) {
  final DeviceNames deviceNames = DeviceNames(
    dependencies.deviceRepository.listDevices(),
  );
  return <MessageSuggestion>[
    for (final ListedTask listed in readListedTasks(dependencies))
      MessageSuggestion(
        label: listed.task.title,
        detail: 'Task · ${listed.group.label.toLowerCase()}',
      ),
    for (final Task job in dependencies.jobRepository.listJobs())
      MessageSuggestion(label: job.title, detail: 'Job'),
    for (final Project project in dependencies.projectRepository.listProjects(
      dependencies.workspaceRepository.currentWorkspace().id,
    ))
      MessageSuggestion(label: project.name, detail: 'Project'),
    for (final Workflow workflow
        in dependencies.workflowRepository.listWorkflows())
      MessageSuggestion(label: workflow.name, detail: 'Workflow'),
    for (final Skill skill in dependencies.skillRepository.listSkills())
      MessageSuggestion(label: skill.name, detail: 'Skill'),
    for (final Rule rule in dependencies.ruleRepository.listRules())
      MessageSuggestion(label: rule.title, detail: 'Rule'),
    for (final Runner runner in dependencies.runnerRepository.listRunners())
      MessageSuggestion(
        label: deviceNames.describeDevice(runner.deviceId),
        detail: runner.online ? _onlineRunnerDetail : _offlineRunnerDetail,
      ),
  ];
}
