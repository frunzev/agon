import 'dart:async';

import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/main_window/api.dart';
import 'package:agent_orchestration/features/tasks/run_task/chat_beside_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/live_run_watch.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_chat_layout.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_conversation_pane.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_decisions.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_failure_banner.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_files.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_header.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_side_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/shown_step.dart';
import 'package:agent_orchestration/features/tasks/shared/task_files_route.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/listed_tasks.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/parts/submit_refusal.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/doer_text.dart';
import 'package:flutter/widgets.dart';

const String _answerActionLabel = 'Answer';

class TaskRunScreen extends StatefulWidget {
  const TaskRunScreen({
    required this.runId,
    required this.dependencies,
    required this.navigation,
    required this.runWindowOpener,
    super.key,
  }) : windowActions = null,
       onAgonChosen = null;

  const TaskRunScreen.inOwnWindow({
    required this.runId,
    required this.dependencies,
    required this.navigation,
    required List<Widget> this.windowActions,
    required VoidCallback this.onAgonChosen,
    super.key,
  }) : runWindowOpener = null;

  final RunId runId;
  final AppDependencies dependencies;
  final AppNavigation navigation;
  final RunWindowOpener? runWindowOpener;
  final List<Widget>? windowActions;
  final VoidCallback? onAgonChosen;

  @override
  State<TaskRunScreen> createState() => _TaskRunScreenState();
}

class _TaskRunScreenState extends State<TaskRunScreen> {
  String? _chosenStepName;
  RunPanelContent? _panelContent;
  DateTime? _handledOpeningAt;
  PanelSide _panelSide = PanelSide.right;

  @override
  Widget build(BuildContext context) {
    final AppDependencies dependencies = widget.dependencies;
    return LiveRunWatch(
      runId: widget.runId,
      taskRepository: dependencies.taskRepository,
      child: ListenableBuilder(
        listenable: Listenable.merge(<Listenable>[
          watchListedTasks(dependencies),
          dependencies.workflowRepository,
          dependencies.projectRepository,
          dependencies.deviceRepository,
          dependencies.runnerRepository,
          dependencies.chatRepository,
          dependencies.agentCatalogRepository,
        ]),
        builder: _buildPage,
      ),
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final AppDependencies dependencies = widget.dependencies;
    final Run run = dependencies.taskRepository.findRun(widget.runId);
    final Task task = dependencies.taskRepository.findTask(run.taskId);
    final Workflow? workflow = findWorkflowForDoer(
      task.doer,
      dependencies.workflowRepository.listWorkflows(),
    );
    final ListedTask listed = describeListedTask(
      task: task,
      latestRun: run,
      approvals: dependencies.approvalRepository.listApprovals(),
      openSteps: dependencies.personStepRepository.listOpenPersonSteps(),
    );
    final RunStep shownStep = findShownStep(
      run: run,
      chosenStepName: _chosenStepName,
    );
    final RunStep stepWithWork = findStepWithWork(
      run: run,
      shownStep: shownStep,
    );
    final OpenPersonStep? question = listed.question;
    final RunFailure? failure = run.failure;

    return RunChatLayout(
      topItems: <Widget>[
        RunHeader(
          run: run,
          listed: listed,
          workflow: workflow,
          shownStep: stepWithWork,
          dependencies: dependencies,
          navigation: widget.navigation,
          runWindowOpener: widget.runWindowOpener,
          windowActions: widget.windowActions,
          onPanelOpened: _showPanel,
        ),
        if (failure != null) _buildFailureBanner(failure),
      ],
      conversation: RunConversationPane(
        run: run,
        listed: listed,
        shownStep: stepWithWork,
        dependencies: dependencies,
        navigation: widget.navigation,
        onFileOpened: _openFile,
      ),
      decisions: buildRunDecisions(
        context: context,
        run: run,
        dependencies: dependencies,
        onAnswered: _answerWithButton,
      ),
      messageBox: RunMessageBox(
        run: run,
        task: task,
        workflow: workflow,
        shownStep: shownStep,
        onAnswer: question == null
            ? null
            : (String answer) => _answerInMessageBox(question, answer),
        dependencies: dependencies,
        draft: widget.navigation.openRunDraft(
          run.id,
          attachFile: (String path) =>
              dependencies.chatRepository.attachFile(run.id, path),
        ),
        onStepChosen: _showStep,
        onAgonChosen: widget.onAgonChosen ?? widget.navigation.askAgon,
      ),
      sidePanel: _buildSidePanel(run, task, stepWithWork),
    );
  }

  SidePanel? _buildSidePanel(Run run, Task task, RunStep shownStep) {
    final RunPanelContent? content = _choosePanelContent(run);
    if (content == null) {
      return null;
    }
    final AppDependencies dependencies = widget.dependencies;
    return SidePanel(
      side: _panelSide,
      content: RunSidePanel(
        content: content,
        side: _panelSide,
        run: run,
        shownStep: shownStep,
        project: findTaskProject(
          task: task,
          projectRepository: dependencies.projectRepository,
        ),
        dependencies: dependencies,
        onFileOpened: _openFile,
        onMoved: _movePanel,
        onClosed: () => _showPanel(null),
      ),
    );
  }

  RunPanelContent? _choosePanelContent(Run run) {
    final OpenedFile? openedFile = findLatestOpenedFile(run);
    final bool isNewlyOpened =
        openedFile != null && openedFile.openedAt != _handledOpeningAt;
    if (!isNewlyOpened) {
      return _panelContent;
    }
    return FileContent(
      taskPath: openedFile.path,
      openedAt: openedFile.openedAt,
    );
  }

  void _openFile(String taskPath) {
    _showPanel(
      FileContent(
        taskPath: taskPath,
        openedAt: widget.dependencies.clock.now(),
      ),
    );
  }

  void _showPanel(RunPanelContent? content) {
    final Run run = widget.dependencies.taskRepository.findRun(widget.runId);
    setState(() {
      _panelContent = content;
      _handledOpeningAt = findLatestOpenedFile(run)?.openedAt;
    });
  }

  void _movePanel() {
    setState(() => _panelSide = _panelSide.opposite);
  }

  Widget _buildFailureBanner(RunFailure failure) {
    final DeviceRepository deviceRepository =
        widget.dependencies.deviceRepository;
    return RunFailureBanner(
      failure: failure,
      deviceNames: DeviceNames(deviceRepository.listDevices()),
      loginPointer: pointToAgentLogin(
        reason: failure.reason,
        runner: failure.runner,
        deviceRepository: deviceRepository,
        navigation: widget.navigation,
      ),
    );
  }

  void _answerWithButton(OpenPersonStep question, String answer) {
    unawaited(
      runShowingRefusal(
        context: context,
        title: question.question,
        actionLabel: _answerActionLabel,
        action: () => _answer(question, answer),
      ),
    );
  }

  Future<SubmitRefusal?> _answerInMessageBox(
    OpenPersonStep question,
    String answer,
  ) {
    return catchRefusal(
      actionLabel: _answerActionLabel,
      action: () => _answer(question, answer),
    );
  }

  Future<void> _answer(OpenPersonStep question, String answer) {
    return widget.dependencies.personStepRepository.answerPersonStep(
      runId: question.runId,
      stepName: question.stepName,
      answer: answer,
    );
  }

  void _showStep(String stepName) {
    setState(() => _chosenStepName = stepName);
  }
}
