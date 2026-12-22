import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_workflow_agents.dart';
import 'package:agent_orchestration/data/gallery/gallery_workflows.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

import '../support/app_harness.dart';
import 'runners_ui_dependencies.dart';
import 'runners_ui_world.dart';

const String _workflowIdPrefix = 'scenario-workflow-';
const TaskId _workflowTaskId = TaskId('scenario-workflow-task');
const int _draftTemplatePosition = 2;

typedef PlacedAgent = ({String agentName, String runnerName});
typedef ScenarioAgent = ({String agentName, RunnerTarget runsOn});

ScenarioAgent placeOnItsRunner(PlacedAgent placed) {
  final DeviceId runnerId = identifyScenarioRunnerDevice(placed.runnerName);
  return (agentName: placed.agentName, runsOn: SpecificRunner(runnerId));
}

Workflow buildScenarioWorkflow({
  required String workflowName,
  required List<ScenarioAgent> agents,
}) {
  final List<WorkflowAgent> workflowAgents = <WorkflowAgent>[
    for (int row = 0; row < agents.length; row += 1)
      buildGalleryAgent(
        workflowName: workflowName,
        name: agents[row].agentName,
        kind: AgentKind.claudeCode,
        runsOn: agents[row].runsOn,
        position: stackedPosition(row),
      ),
  ];

  return Workflow(
    id: WorkflowId('$_workflowIdPrefix$workflowName'),
    name: workflowName,
    availability: const AllWorkspaces(),
    agents: workflowAgents,
    connections: connectInOrder(workflowAgents),
    signature: null,
  );
}

FakeWorkflowRepository _buildWorkflowRepository({
  required AppDependencies base,
  required List<Workflow> workflows,
}) {
  return FakeWorkflowRepository(
    workflows: workflows,
    changes: const <WorkflowChange>[],
    clock: base.clock,
    currentDeviceId: base.deviceRepository.currentDevice().id,
    draftTemplate: galleryWorkflows[_draftTemplatePosition],
    drafterDeviceId: GalleryDeviceIds.officeServer,
    draftStepDelay: Duration.zero,
    workspaceRepository: base.workspaceRepository,
  );
}

AppDependencies buildWorkflowBuilderDependencies({
  required List<String> runnerNames,
  required List<Workflow> workflows,
}) {
  final AppDependencies base = buildRunnersUiDependencies(
    runners: <PairedRunner>[
      for (final String runnerName in runnerNames)
        (name: runnerName, isOnline: true),
    ],
    tasks: const <RunningTask>[],
  );

  return replaceRepositories(
    base,
    workflowRepository: _buildWorkflowRepository(
      base: base,
      workflows: workflows,
    ),
  );
}

List<RunStep> _buildRunningSteps(Workflow workflow, List<PlacedAgent> agents) {
  final List<RunStep> steps = <RunStep>[];
  for (int row = 0; row < agents.length; row += 1) {
    final bool isLast = row == agents.length - 1;
    steps.add(
      buildScenarioStep(
        name: agents[row].agentName,
        agentId: workflow.agents[row].id,
        runnerId: identifyScenarioRunnerDevice(agents[row].runnerName),
        status: isLast ? StepStatus.running : StepStatus.done,
      ),
    );
  }
  return steps;
}

AppDependencies buildRunningWorkflowDependencies({
  required String taskTitle,
  required Workflow workflow,
  required List<PlacedAgent> agents,
}) {
  final List<String> runnerNames = <String>[
    for (final PlacedAgent agent in agents) agent.runnerName,
  ];
  final AppDependencies base = buildWorkflowBuilderDependencies(
    runnerNames: runnerNames,
    workflows: <Workflow>[workflow],
  );
  final Task task = buildScenarioTask(
    taskId: _workflowTaskId,
    title: taskTitle,
    doer: WorkflowDoer(workflow.id),
  );
  final Run run = buildScenarioRun(
    taskId: _workflowTaskId,
    steps: _buildRunningSteps(workflow, agents),
    startedBy: base.deviceRepository.currentDevice().id,
  );

  final FakeTaskRepository taskRepository = FakeTaskRepository(
    tasks: <Task>[task],
    runs: <Run>[run],
    clock: base.clock,
    currentDeviceId: base.deviceRepository.currentDevice().id,
    workflowRepository: base.workflowRepository as FakeWorkflowRepository,
  );
  taskRepository.linkPlaces((
    workspaceRepository: base.workspaceRepository,
    projectRepository: base.projectRepository,
  ));

  return replaceRepositories(base, taskRepository: taskRepository);
}
