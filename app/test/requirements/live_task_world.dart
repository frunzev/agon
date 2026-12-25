import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/person_step_repository.dart';
import 'package:agent_orchestration/data/rules/agent_kind_label.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/data/rules/run_step_progress.dart';
import 'package:flutter/foundation.dart';

import '../support/answering_task_repository.dart';
import '../support/app_harness.dart';
import '../support/arriving_approval_repository.dart';
import '../support/run_copies.dart';

const ProjectId _scenarioProject = GalleryProjectIds.acmeApp;
final String _defaultAgentStep = labelAgentKind(AgentKind.claudeCode);

final class ArrivingPersonStepRepository extends ChangeNotifier
    implements PersonStepRepository {
  List<OpenPersonStep> _openSteps = const <OpenPersonStep>[];

  void ask(OpenPersonStep question) {
    _openSteps = <OpenPersonStep>[..._openSteps, question];
    notifyListeners();
  }

  @override
  List<OpenPersonStep> listOpenPersonSteps() => _openSteps;

  @override
  Future<void> answerPersonStep({
    required RunId runId,
    required String stepName,
    required String answer,
  }) async {
    _openSteps = <OpenPersonStep>[
      for (final OpenPersonStep question in _openSteps)
        if (question.runId != runId || question.stepName != stepName) question,
    ];
    notifyListeners();
  }
}

Task buildLiveTask({
  required String title,
  required TaskStatus status,
  ProjectId projectId = _scenarioProject,
  AgentKind agent = AgentKind.claudeCode,
}) {
  return Task.fromDraft(
    id: TaskId('task-$title'),
    draft: TaskDraft(
      title: title,
      details: 'Do what the title says',
      projectId: projectId,
      doer: OneAgentDoer(agent),
      runsOn: const AnyFreeRunner(),
      agentPlace: AgentPlace.localProcess,
      skills: const <SkillId>[],
      usesAutomaticSkills: true,
      approvalPolicy: null,
    ),
    schedule: null,
    status: status,
    createdAt: galleryNow,
  );
}

Run buildLiveRun(Task task, StepStatus stepStatus) {
  final Run planned = createRun(
    runId: identifyLiveRun(task.title),
    task: task,
    workflow: null,
    number: 1,
    startedBy: GalleryDeviceIds.airLaptop,
    at: galleryNow,
  );
  final RunStep step = rescheduleStep(
    template: placeStepOnRunner(
      planned.steps.single,
      GalleryDeviceIds.officeServer,
    ),
    status: stepStatus,
    startedAt: galleryNow,
    finishedAt: null,
  );
  return planned.withProgress(
    nextStatus: deriveRunStatus(<RunStep>[step]),
    nextSteps: <RunStep>[step],
    nextFinishedAt: null,
  );
}

RunId identifyLiveRun(String title) => RunId('run-$title');

OpenPersonStep buildLiveQuestion(
  String title, {
  String? stepName,
  String question = 'Which branch should it use?',
  List<String> choices = const <String>['main', 'release'],
}) {
  return OpenPersonStep(
    runId: identifyLiveRun(title),
    taskId: TaskId('task-$title'),
    stepName: stepName ?? _defaultAgentStep,
    question: question,
    choices: choices,
    askedAt: galleryNow,
  );
}

ApprovalRequest buildLiveApproval(String title) {
  return ApprovalRequest(
    id: ApprovalId('approval-$title'),
    runId: identifyLiveRun(title),
    action: PushCommitsAction(
      repository: 'github.com/acme/app',
      branch: 'main',
      commits: const <String>['Fix the login'],
    ),
    requestedBy: GalleryDeviceIds.officeServer,
    requestedAt: galleryNow,
    decision: null,
  );
}

final class LiveTasks {
  LiveTasks(this.base);

  final AppDependencies base;
  final ArrivingApprovalRepository approvals = ArrivingApprovalRepository();
  final ArrivingPersonStepRepository questions =
      ArrivingPersonStepRepository();

  late final AnsweringTaskRepository taskRepository;

  AppDependencies install({
    required List<Task> tasks,
    required List<Run> runs,
  }) {
    taskRepository = AnsweringTaskRepository(
      FakeTaskRepository(
        tasks: tasks,
        runs: runs,
        clock: base.clock,
        currentDeviceId: GalleryDeviceIds.airLaptop,
        workflowRepository: base.workflowRepository as FakeWorkflowRepository,
      ),
    );
    return replaceRepositories(
      base,
      taskRepository: taskRepository,
      approvalRepository: approvals,
      personStepRepository: questions,
      chatRepository: FakeChatRepository(
        conversations: const <Conversation>[],
        taskRepository: taskRepository,
        clock: base.clock,
      ),
    );
  }
}
