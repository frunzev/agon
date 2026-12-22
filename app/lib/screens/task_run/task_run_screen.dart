import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/repository/approval_repository.dart';
import 'package:agent_orchestration/data/repository/chat_repository.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';
import 'package:agent_orchestration/data/repository/person_step_repository.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/requirement_review_repository.dart';
import 'package:agent_orchestration/data/repository/runner_repository.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/data/rules/device_runners.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/doer_text.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/screens/requirements/requirements_board.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/shared/live_run_watch.dart';
import 'package:agent_orchestration/screens/shared/person_step_questions.dart';
import 'package:agent_orchestration/screens/task_run/message_steps.dart';
import 'package:agent_orchestration/screens/task_run/run_banners.dart';
import 'package:agent_orchestration/screens/task_run/run_chat_layout.dart';
import 'package:agent_orchestration/screens/task_run/run_connection_notices.dart';
import 'package:agent_orchestration/screens/task_run/run_conversation_panel.dart';
import 'package:agent_orchestration/screens/task_run/run_facts_section.dart';
import 'package:agent_orchestration/screens/task_run/run_page_header.dart';
import 'package:agent_orchestration/screens/task_run/run_steps_section.dart';
import 'package:agent_orchestration/screens/task_run/run_summary.dart';
import 'package:agent_orchestration/screens/task_run/shown_step.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/theme/page_metrics.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/fact_list.dart';
import 'package:agent_orchestration/widgets/gaps.dart';
import 'package:agent_orchestration/windows/run_window_opener.dart';

const String _sendLabel = 'Send';
const String _showRequirementsLabel = 'Requirements';
const String _hideRequirementsLabel = 'Hide requirements';

class TaskRunScreen extends StatefulWidget {
  const TaskRunScreen({
    required this.runId,
    required this.taskRepository,
    required this.workflowRepository,
    required this.projectRepository,
    required this.deviceRepository,
    required this.approvalRepository,
    required this.personStepRepository,
    required this.runnerRepository,
    required this.chatRepository,
    required this.fileRepository,
    required this.requirementReviewRepository,
    required this.clock,
    required this.navigation,
    required this.runWindowOpener,
    super.key,
  });

  final RunId runId;
  final TaskRepository taskRepository;
  final WorkflowRepository workflowRepository;
  final ProjectRepository projectRepository;
  final DeviceRepository deviceRepository;
  final ApprovalRepository approvalRepository;
  final PersonStepRepository personStepRepository;
  final RunnerRepository runnerRepository;
  final ChatRepository chatRepository;
  final FileRepository fileRepository;
  final RequirementReviewRepository requirementReviewRepository;
  final Clock clock;
  final AppNavigation navigation;
  final RunWindowOpener? runWindowOpener;

  @override
  State<TaskRunScreen> createState() => _TaskRunScreenState();
}

class _TaskRunScreenState extends State<TaskRunScreen> {
  String? _chosenStepName;
  bool _showsRequirements = false;

  @override
  Widget build(BuildContext context) {
    return LiveRunWatch(
      runId: widget.runId,
      taskRepository: widget.taskRepository,
      child: ListenableBuilder(
        listenable: Listenable.merge(<Listenable>[
          widget.taskRepository,
          widget.workflowRepository,
          widget.projectRepository,
          widget.deviceRepository,
          widget.approvalRepository,
          widget.personStepRepository,
          widget.runnerRepository,
          widget.chatRepository,
        ]),
        builder: _buildPage,
      ),
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final Run run = widget.taskRepository.findRun(widget.runId);
    final Task task = widget.taskRepository.findTask(run.taskId);
    final Workflow? workflow = findWorkflowForDoer(
      task.doer,
      widget.workflowRepository.listWorkflows(),
    );
    final DeviceNames deviceNames = DeviceNames(
      widget.deviceRepository.listDevices(),
    );
    final DateTime now = widget.clock.now();
    final String runLabel = describeRunLabel(
      task: task,
      workflow: workflow,
      run: run,
    );
    final RunStep shownStep = findShownStep(
      run: run,
      chosenStepName: _chosenStepName,
    );
    final Conversation conversation = widget.chatRepository.findConversation(
      run.id,
    );
    final String runnerName = describeStepRunnerName(
      step: shownStep,
      deviceNames: deviceNames,
    );

    return RunChatLayout(
      topItems: <Widget>[
        RunPageHeader(
          run: run,
          task: task,
          runLabel: runLabel,
          summary: describeRunSummary(
            run: run,
            task: task,
            projectRepository: widget.projectRepository,
            now: now,
          ),
          taskRepository: widget.taskRepository,
          navigation: widget.navigation,
          runWindowOpener: widget.runWindowOpener,
          requirementsToggle: _buildRequirementsToggle(),
        ),
        ...RunBanners(
          approvalRepository: widget.approvalRepository,
          runnerRepository: widget.runnerRepository,
          deviceRepository: widget.deviceRepository,
          navigation: widget.navigation,
        ).buildBanners(run: run, task: task, deviceNames: deviceNames),
        ...buildConnectionNotices(
          run: run,
          shownStep: shownStep,
          conversation: conversation,
          runnerName: runnerName,
          thisDevice: widget.deviceRepository.currentDevice(),
        ),
        for (final OpenPersonStep question in findQuestionsForRun(
          widget.personStepRepository.listOpenPersonSteps(),
          run.id,
        ))
          _buildQuestionCard(question, run, workflow, now),
      ],
      stepsPanel: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: spaceVertically(<Widget>[
          RunStepsSection(
            run: run,
            task: task,
            workflow: workflow,
            deviceNames: deviceNames,
            now: now,
            shownStep: shownStep,
            onStepChosen: _showStep,
          ),
          RunFactsSection(facts: _buildFacts(run, task, shownStep)),
        ], pageGap),
      ),
      conversation: RunConversationPanel(
        run: run,
        shownStep: shownStep,
        conversation: conversation,
        runnerName: runnerName,
        onSend: (String text) =>
            _sendMessage(context, runLabel: runLabel, text: text),
      ),
      requirements: _showsRequirements
          ? _buildRequirementsBoard(task.projectId)
          : null,
    );
  }

  Widget _buildRequirementsToggle() {
    return AppButton.secondary(
      label: _showsRequirements
          ? _hideRequirementsLabel
          : _showRequirementsLabel,
      onPressed: () =>
          setState(() => _showsRequirements = !_showsRequirements),
    );
  }

  Widget _buildRequirementsBoard(ProjectId projectId) {
    return RequirementsBoard(
      key: ValueKey<ProjectId>(projectId),
      project: widget.projectRepository.findProject(projectId),
      fileRepository: widget.fileRepository,
      requirementReviewRepository: widget.requirementReviewRepository,
      onSendToAgent: (String text) =>
          widget.chatRepository.sendMessage(widget.runId, text),
    );
  }

  List<Fact> _buildFacts(Run run, Task task, RunStep shownStep) {
    final DeviceId? runnerId = shownStep.runner;
    final Runner? runner = runnerId == null
        ? null
        : findDeviceRunner(
            runners: widget.runnerRepository.listRunners(),
            deviceId: runnerId,
          );

    return <Fact>[
      describeSessionFact(run.agentSession),
      ...buildRunnerFacts(runner: runner, place: task.agentPlace),
    ];
  }

  Widget _buildQuestionCard(
    OpenPersonStep question,
    Run run,
    Workflow? workflow,
    DateTime now,
  ) {
    final PersonStepQuestions builder = PersonStepQuestions(
      taskRepository: widget.taskRepository,
      workflowRepository: widget.workflowRepository,
      personStepRepository: widget.personStepRepository,
    );
    return builder.buildCardOnRunPage(
      openStep: question,
      run: run,
      workflow: workflow,
      now: now,
    );
  }

  void _showStep(RunStep step) {
    setState(() => _chosenStepName = step.name);
  }

  Future<ActionOutcome> _sendMessage(
    BuildContext context, {
    required String runLabel,
    required String text,
  }) async {
    final RunStep recipient = findMessageStep(
      run: widget.taskRepository.findRun(widget.runId),
      sentAt: widget.clock.now(),
    );
    final ActionOutcome outcome = await runShowingRefusal(
      context: context,
      title: runLabel,
      actionLabel: _sendLabel,
      action: () => widget.chatRepository.sendMessage(widget.runId, text),
    );
    if (outcome == ActionOutcome.done && mounted) {
      _showStep(recipient);
    }
    return outcome;
  }
}
