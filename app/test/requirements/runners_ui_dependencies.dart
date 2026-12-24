import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

import '../support/app_harness.dart';
import 'runners_ui_world.dart';

const String _runnerDevicePrefix = 'scenario-runner-';
const String _taskPrefix = 'scenario-task-';
const String _runSuffix = '-run';
const String _workStepName = 'Work';
const int _slotsPerRunner = 2;
const Duration _stepRunningTime = Duration(minutes: 5);
const Duration _stepRestTime = Duration(minutes: 1);
const ProjectId _taskProjectId = GalleryProjectIds.acmeApp;

DeviceId identifyScenarioRunnerDevice(String runnerName) {
  return DeviceId('$_runnerDevicePrefix$runnerName');
}

Device _buildRunnerDevice({
  required String runnerName,
  required DeviceId approvedBy,
  required WorkspaceId workspaceId,
}) {
  return Device(
    id: identifyScenarioRunnerDevice(runnerName),
    name: runnerName,
    role: DeviceRole.runner,
    kind: DeviceKind.computer,
    keyKind: HardwareKeyKind.tpm,
    signingPublicKey: const <int>[],
    sealingPublicKey: const <int>[],
    workspaces: <WorkspaceId>[workspaceId],
    pairedAt: galleryNow,
    approvedBy: approvedBy,
    lastSeen: galleryNow,
    revoked: false,
  );
}

int _countTasksOn(String runnerName, List<RunningTask> tasks) {
  int count = 0;
  for (final RunningTask task in tasks) {
    if (task.runnerName == runnerName) {
      count += 1;
    }
  }
  return count;
}

Runner _buildRunnerRecord({
  required PairedRunner runner,
  required List<RunningTask> tasks,
}) {
  return Runner(
    deviceId: identifyScenarioRunnerDevice(runner.name),
    labels: const <String>[],
    slotsTotal: _slotsPerRunner,
    slotsBusy: _countTasksOn(runner.name, tasks),
    link: RunnerLink.direct,
    online: runner.isOnline,
    acceptingNewRuns: true,
    offers: const <AgentPlace>[defaultAgentPlace],
    allowedHosts: const <String>[],
  );
}

Task buildScenarioTask({
  required TaskId taskId,
  required String title,
  required TaskDoer doer,
}) {
  return Task.fromDraft(
    id: taskId,
    draft: TaskDraft(
      title: title,
      details: title,
      projectId: _taskProjectId,
      doer: doer,
      runsOn: const AnyFreeRunner(),
      agentPlace: defaultAgentPlace,
      skills: const <SkillId>[],
      usesAutomaticSkills: false,
      approvalPolicy: null,
    ),
    schedule: null,
    status: TaskStatus.running,
    createdAt: galleryNow,
  );
}

RunStep buildScenarioStep({
  required String name,
  required WorkflowAgentId? agentId,
  required DeviceId runnerId,
  required StepStatus status,
}) {
  return RunStep(
    name: name,
    agentId: agentId,
    runner: runnerId,
    status: status,
    startedAt: galleryNow.subtract(_stepRunningTime),
    finishedAt: status == StepStatus.running
        ? null
        : galleryNow.subtract(_stepRestTime),
    result: null,
    outcome: null,
    loopSource: null,
    earlierRounds: const <EarlierRound>[],
  );
}

Run buildScenarioRun({
  required TaskId taskId,
  required List<RunStep> steps,
  required DeviceId startedBy,
}) {
  return Run(
    id: RunId('${taskId.value}$_runSuffix'),
    taskId: taskId,
    number: 1,
    status: RunStatus.running,
    steps: steps,
    log: <LogLine>[
      for (final RunStep step in steps)
        LogLine(
          at: galleryNow,
          stepName: step.name,
          text: 'Started the agent',
          isError: false,
          toolActivity: null,
        ),
    ],
    chat: const <ChatMessage>[],
    failure: null,
    link: RunnerLink.direct,
    linkLostAt: null,
    agentSession: null,
    worktreeBranch: null,
    startedBy: startedBy,
    startedAt: galleryNow,
    finishedAt: null,
    notes: const <RunNote>[],
  );
}

AppDependencies buildRunnersUiDependencies({
  required List<PairedRunner> runners,
  required List<RunningTask> tasks,
}) {
  final AppDependencies base = buildGalleryDependencies();
  final Device thisDevice = base.deviceRepository.currentDevice();
  final WorkspaceId workspaceId = base.workspaceRepository
      .currentWorkspace()
      .id;

  final FakeDeviceRepository devices = FakeDeviceRepository(
    devices: <Device>[
      thisDevice,
      for (final PairedRunner runner in runners)
        _buildRunnerDevice(
          runnerName: runner.name,
          approvedBy: thisDevice.id,
          workspaceId: workspaceId,
        ),
    ],
    currentDeviceId: thisDevice.id,
    peerAddressProblem: null,
    gitlessFolderPaths: const <String>{},
  );

  final FakeRunnerRepository runnerRecords = FakeRunnerRepository(
    runners: <Runner>[
      for (final PairedRunner runner in runners)
        _buildRunnerRecord(runner: runner, tasks: tasks),
    ],
    deviceRepository: devices,
    workspaceRepository: base.workspaceRepository,
    thisDeviceOffers: null,
    thisRunnerProblem: null,
  );

  final List<Task> taskRecords = <Task>[];
  final List<Run> runRecords = <Run>[];
  for (int index = 0; index < tasks.length; index += 1) {
    final RunningTask task = tasks[index];
    final TaskId taskId = TaskId('$_taskPrefix$index');
    taskRecords.add(
      buildScenarioTask(
        taskId: taskId,
        title: task.title,
        doer: const OneAgentDoer(AgentKind.claudeCode),
      ),
    );
    final RunStep workStep = buildScenarioStep(
      name: _workStepName,
      agentId: null,
      runnerId: identifyScenarioRunnerDevice(task.runnerName),
      status: StepStatus.running,
    );
    runRecords.add(
      buildScenarioRun(
        taskId: taskId,
        steps: <RunStep>[workStep],
        startedBy: thisDevice.id,
      ),
    );
  }

  final FakeTaskRepository taskRepository = FakeTaskRepository(
    tasks: taskRecords,
    runs: runRecords,
    clock: base.clock,
    currentDeviceId: thisDevice.id,
    workflowRepository: base.workflowRepository as FakeWorkflowRepository,
  );
  taskRepository.linkPlaces((
    workspaceRepository: base.workspaceRepository,
    projectRepository: base.projectRepository,
  ));

  return replaceRepositories(
    base,
    deviceRepository: devices,
    runnerRepository: runnerRecords,
    taskRepository: taskRepository,
  );
}
