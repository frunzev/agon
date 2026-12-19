import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/chat_repository.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/requirement_review_repository.dart';
import 'package:agent_orchestration/data/repository/runner_repository.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/data/rules/device_runners.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/doer_text.dart';
import 'package:agent_orchestration/screens/chat/chat_page_layout.dart';
import 'package:agent_orchestration/screens/chat/chat_run_context.dart';
import 'package:agent_orchestration/screens/requirements/requirements_board.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/shared/live_run_watch.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

const String _sendLabel = 'Send';

class ChatScreen extends StatelessWidget {
  const ChatScreen({
    required this.runId,
    required this.taskRepository,
    required this.workflowRepository,
    required this.chatRepository,
    required this.runnerRepository,
    required this.deviceRepository,
    required this.projectRepository,
    required this.fileRepository,
    required this.requirementReviewRepository,
    required this.navigation,
    super.key,
  });

  final RunId runId;
  final TaskRepository taskRepository;
  final WorkflowRepository workflowRepository;
  final ChatRepository chatRepository;
  final RunnerRepository runnerRepository;
  final DeviceRepository deviceRepository;
  final ProjectRepository projectRepository;
  final FileRepository fileRepository;
  final RequirementReviewRepository requirementReviewRepository;
  final AppNavigation navigation;

  ChatRunContext _readRunContext() {
    final Run run = taskRepository.findRun(runId);
    final Task task = taskRepository.findTask(run.taskId);

    return ChatRunContext(
      run: run,
      task: task,
      workflow: findWorkflowForDoer(
        task.doer,
        workflowRepository.listWorkflows(),
      ),
      deviceNames: DeviceNames(deviceRepository.listDevices()),
    );
  }

  @override
  Widget build(BuildContext context) {
    return LiveRunWatch(
      runId: runId,
      taskRepository: taskRepository,
      child: ListenableBuilder(
        listenable: Listenable.merge(<Listenable>[
          taskRepository,
          chatRepository,
          runnerRepository,
          deviceRepository,
        ]),
        builder: _buildPage,
      ),
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final ChatRunContext runContext = _readRunContext();
    final DeviceId? runnerId = runContext.runnerId;
    final Runner? runner = runnerId == null
        ? null
        : findDeviceRunner(
            runners: runnerRepository.listRunners(),
            deviceId: runnerId,
          );

    return ChatPageLayout(
      runContext: runContext,
      conversation: chatRepository.findConversation(runId),
      runner: runner,
      thisDevice: deviceRepository.currentDevice(),
      onBack: _returnToRun,
      onSend: (String text) =>
          _sendMessage(context, title: runContext.agentTitle, text: text),
      requirements: RequirementsBoard(
        key: ValueKey<ProjectId>(runContext.task.projectId),
        project: projectRepository.findProject(runContext.task.projectId),
        fileRepository: fileRepository,
        requirementReviewRepository: requirementReviewRepository,
        onSendToAgent: (String text) =>
            chatRepository.sendMessage(runId, text),
      ),
    );
  }

  void _returnToRun() {
    navigation.returnTo(TaskRunRoute(runId));
  }

  Future<ActionOutcome> _sendMessage(
    BuildContext context, {
    required String title,
    required String text,
  }) {
    return runShowingRefusal(
      context: context,
      title: title,
      actionLabel: _sendLabel,
      action: () => chatRepository.sendMessage(runId, text),
    );
  }
}
