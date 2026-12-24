import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/chat_repository.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/screens/chat/chat_composer.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/screens/requirements/requirements_source.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/shared/live_run_watch.dart';
import 'package:agent_orchestration/screens/task_run/run_conversation_view.dart';
import 'package:agent_orchestration/screens/task_run/shown_step.dart';
import 'package:agent_orchestration/screens/tasks/created_task_start.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

const String requirementsChatTitle = 'Requirements chat';
const String _agentName = 'Agent';
const String _startChatLabel = 'Start a chat';
const String _newChatLabel = 'New chat';
const double _chatHeight = 560;
const String _chatIntro =
    'Talk with an agent about the requirements in $requirementsFolder/. '
    'It can edit the .feature files and $requirementsFolder/metadata.json '
    'and commit; its push asks for your approval.';

typedef RunMessageSending = Future<ActionOutcome> Function(
  RunId runId,
  String text,
);

String buildRequirementsChatDetails(Project project) {
  return 'You help review the requirements of the project ${project.name}. '
      'They are the Gherkin scenarios in $requirementsFolder/*.feature. '
      'When you check that the code meets a scenario, add 1 to "checks" '
      'and set "tests" to its number of Gherkin tests in its entry of '
      '$requirementsFolder/metadata.json, keyed by feature file and the '
      'full Scenario line. Never approve a scenario: only a person '
      'approves, in Agon. Commit your changes on your branch.';
}

String buildAskAgentMessage(RequirementScenario scenario) {
  return 'Look at "${scenario.name}" in '
      '$requirementsFolder/${scenario.feature}: does the code meet it, '
      'and is it well written?';
}

String buildDeleteRequestMessage(RequirementScenario scenario) {
  return 'Delete "${scenario.name}" from '
      '$requirementsFolder/${scenario.feature}, with its entry in '
      '$requirementsFolder/metadata.json, and commit.';
}

RunId? findLatestRequirementsRun({
  required TaskRepository taskRepository,
  required ProjectId projectId,
}) {
  Run? latestRun;
  for (final Task task in taskRepository.listTasks()) {
    final bool isChat =
        task.projectId == projectId && task.title == requirementsChatTitle;
    if (!isChat) {
      continue;
    }
    for (final Run run in taskRepository.listRuns(task.id)) {
      if (latestRun == null || run.startedAt.isAfter(latestRun.startedAt)) {
        latestRun = run;
      }
    }
  }
  return latestRun?.id;
}

Future<RunId> startRequirementsChat({
  required TaskRepository taskRepository,
  required Project project,
}) async {
  final Task task = await taskRepository.createTask(
    TaskDraft(
      title: requirementsChatTitle,
      details: buildRequirementsChatDetails(project),
      projectId: project.id,
      doer: const OneAgentDoer(AgentKind.claudeCode),
      runsOn: const AnyFreeRunner(),
      agentPlace: defaultAgentPlace,
      skills: const <SkillId>[],
      usesAutomaticSkills: true,
      approvalPolicy: null,
    ),
  );
  final Run run = await startCreatedTask(
    taskRepository: taskRepository,
    taskId: task.id,
  );
  return run.id;
}

class RequirementsChatPanel extends StatelessWidget {
  const RequirementsChatPanel({
    required this.runId,
    required this.taskRepository,
    required this.chatRepository,
    required this.onStart,
    required this.onSend,
    super.key,
  });

  final RunId? runId;
  final TaskRepository taskRepository;
  final ChatRepository chatRepository;
  final VoidCallback onStart;
  final RunMessageSending onSend;

  @override
  Widget build(BuildContext context) {
    final RunId? currentRunId = runId;
    return Container(
      height: _chatHeight,
      padding: const EdgeInsets.all(AppSpacing.space4),
      decoration: BoxDecoration(
        color: context.colors.raised,
        borderRadius: BorderRadius.circular(AppRadii.panel),
        border: Border.all(color: context.colors.line),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Row(
            children: <Widget>[
              Expanded(
                child: Text(
                  requirementsChatTitle,
                  style: context.textStyles.bodyBold,
                ),
              ),
              AppButton.secondary(
                label: currentRunId == null ? _startChatLabel : _newChatLabel,
                onPressed: onStart,
              ),
            ],
          ),
          const SizedBox(height: AppSpacing.space3),
          Expanded(
            child: currentRunId == null
                ? Text(_chatIntro, style: context.textStyles.bodyMuted)
                : _buildConversation(currentRunId),
          ),
        ],
      ),
    );
  }

  Widget _buildConversation(RunId currentRunId) {
    return LiveRunWatch(
      runId: currentRunId,
      taskRepository: taskRepository,
      child: ListenableBuilder(
        listenable: Listenable.merge(<Listenable>[
          taskRepository,
          chatRepository,
        ]),
        builder: (BuildContext context, Widget? _) =>
            _buildConversationPanel(context, currentRunId),
      ),
    );
  }

  Widget _buildConversationPanel(BuildContext context, RunId currentRunId) {
    final Run run;
    try {
      run = taskRepository.findRun(currentRunId);
    } on RecordNotFound {
      return Text(_chatIntro, style: context.textStyles.bodyMuted);
    }
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(
          child: RunConversationView(
            run: run,
            step: findShownStep(run: run, chosenStepName: null),
            conversation: chatRepository.findConversation(run.id),
            runnerName: _agentName,
          ),
        ),
        ChatComposer(onSend: (String text) => onSend(run.id, text)),
      ],
    );
  }
}
