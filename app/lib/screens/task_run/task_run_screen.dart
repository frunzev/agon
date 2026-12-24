import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/listed_tasks.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/rules/place_offers.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/doer_text.dart';
import 'package:agent_orchestration/presentation/project_names.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/shared/agent_login_pointer.dart';
import 'package:agent_orchestration/screens/shared/live_run_watch.dart';
import 'package:agent_orchestration/screens/task_run/no_place_state.dart';
import 'package:agent_orchestration/screens/task_run/not_pushed_banner.dart';
import 'package:agent_orchestration/screens/task_run/run_chat_layout.dart';
import 'package:agent_orchestration/screens/task_run/run_conversation_view.dart';
import 'package:agent_orchestration/screens/task_run/run_decisions.dart';
import 'package:agent_orchestration/screens/task_run/run_failure_banner.dart';
import 'package:agent_orchestration/screens/task_run/run_files_route.dart';
import 'package:agent_orchestration/screens/task_run/run_message_box.dart';
import 'package:agent_orchestration/screens/task_run/run_page_header.dart';
import 'package:agent_orchestration/screens/task_run/run_retry_button.dart';
import 'package:agent_orchestration/screens/task_run/run_state_label.dart';
import 'package:agent_orchestration/screens/task_run/run_summary.dart';
import 'package:agent_orchestration/screens/task_run/shown_step.dart';
import 'package:agent_orchestration/screens/task_run/step_activity.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/status_label.dart';
import 'package:agent_orchestration/windows/run_window_opener.dart';

const String _answerActionLabel = 'Answer';
const SectionRoute _devicesRoute = SectionRoute(AppSection.devices);

class TaskRunScreen extends StatefulWidget {
  const TaskRunScreen({
    required this.runId,
    required this.dependencies,
    required this.navigation,
    required this.runWindowOpener,
    super.key,
  }) : windowActions = null;

  const TaskRunScreen.inOwnWindow({
    required this.runId,
    required this.dependencies,
    required this.navigation,
    required List<Widget> this.windowActions,
    super.key,
  }) : runWindowOpener = null;

  final RunId runId;
  final AppDependencies dependencies;
  final AppNavigation navigation;
  final RunWindowOpener? runWindowOpener;
  final List<Widget>? windowActions;

  @override
  State<TaskRunScreen> createState() => _TaskRunScreenState();
}

class _TaskRunScreenState extends State<TaskRunScreen> {
  String? _chosenStepName;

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
    final OpenPersonStep? question = listed.question;
    final RunFailure? failure = run.failure;

    return RunChatLayout(
      topItems: <Widget>[
        _buildHeader(context, run, listed, workflow),
        if (failure != null) _buildFailureBanner(failure),
      ],
      conversation: _buildConversation(run, listed, shownStep),
      decisions: _buildDecisions(context, listed),
      messageBox: RunMessageBox(
        run: run,
        task: task,
        workflow: workflow,
        shownStep: shownStep,
        onAnswer: question == null
            ? null
            : (String answer) => _answer(task, question, answer),
        dependencies: dependencies,
        onStepChosen: _showStep,
      ),
    );
  }

  Widget _buildHeader(
    BuildContext context,
    Run run,
    ListedTask listed,
    Workflow? workflow,
  ) {
    final AppDependencies dependencies = widget.dependencies;
    final Task task = listed.task;
    final StatusLabel state = buildRunStateLabel(
      run: run,
      listed: listed,
      runners: dependencies.runnerRepository.listRunners(),
    );
    final List<Widget>? windowActions = widget.windowActions;
    if (windowActions != null) {
      return RunWindowHeader(
        title: task.title,
        state: state,
        actions: <Widget>[
          ?buildRetryButton(
            context: context,
            run: run,
            task: task,
            taskRepository: dependencies.taskRepository,
          ),
          ...windowActions,
        ],
      );
    }

    return RunPageHeader(
      run: run,
      task: task,
      state: state,
      summary: describeRunSummary(
        run: run,
        workflow: workflow,
        projectName: describeProjectName(
          projectRepository: dependencies.projectRepository,
          projectId: task.projectId,
        ),
        now: dependencies.clock.now(),
      ),
      filesRoute: findRunFilesRoute(
        run: run,
        task: task,
        projectRepository: dependencies.projectRepository,
      ),
      taskRepository: dependencies.taskRepository,
      navigation: widget.navigation,
      runWindowOpener: widget.runWindowOpener,
    );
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

  Widget _buildConversation(Run run, ListedTask listed, RunStep shownStep) {
    final AppDependencies dependencies = widget.dependencies;
    final DeviceNames deviceNames = DeviceNames(
      dependencies.deviceRepository.listDevices(),
    );
    return RunConversationView(
      run: run,
      step: shownStep,
      conversation: dependencies.chatRepository.findConversation(run.id),
      runnerName: describeStepRunnerName(
        step: shownStep,
        deviceNames: deviceNames,
      ),
      closing: <Widget>[
        if (_isMissingPlace(run, listed.task))
          NoPlaceState(
            place: listed.task.agentPlace,
            onOpenDevices: _offerDevices(),
          ),
        if (listed.keptBranches.isNotEmpty)
          NotPushedBanner(
            keptBranches: listed.keptBranches,
            deviceNames: deviceNames,
          ),
      ],
    );
  }

  bool _isMissingPlace(Run run, Task task) {
    return isWaitingForPlace(
      run: run,
      place: task.agentPlace,
      runners: widget.dependencies.runnerRepository.listRunners(),
    );
  }

  VoidCallback? _offerDevices() {
    if (!widget.navigation.canOpen(_devicesRoute)) {
      return null;
    }
    return () => widget.navigation.openRoute(_devicesRoute);
  }

  List<Widget> _buildDecisions(BuildContext context, ListedTask listed) {
    final ApprovalRequest? approval = listed.approval;
    final OpenPersonStep? question = listed.question;
    return <Widget>[
      if (approval != null)
        buildApprovalDecision(
          context: context,
          request: approval,
          dependencies: widget.dependencies,
        ),
      if (question != null)
        buildQuestionDecision(
          question: question,
          onAnswered: (String answer) =>
              unawaited(_answer(listed.task, question, answer)),
        ),
    ];
  }

  Future<ActionOutcome> _answer(
    Task task,
    OpenPersonStep question,
    String answer,
  ) {
    return runShowingRefusal(
      context: context,
      title: task.title,
      actionLabel: _answerActionLabel,
      action: () => widget.dependencies.personStepRepository.answerPersonStep(
        runId: question.runId,
        stepName: question.stepName,
        answer: answer,
      ),
    );
  }

  void _showStep(String stepName) {
    setState(() => _chosenStepName = stepName);
  }
}
