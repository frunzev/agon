import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/workflow_commands.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import 'real_stack.dart';
import 'stack_waiting.dart';

const String plannerAgentName = 'plan';
const String plannerAgentTask = 'Read the code and write a plan.';
const WorkflowAgentId plannerAgentId = WorkflowAgentId(
  '00000000-0000-0000-0000-000000000011',
);

Future<node.WorkflowView> createWorkflowOnNode(
  WidgetTester tester, {
  required RealStack stack,
  required String workflowName,
}) {
  final node.WorkflowAgent planner = node.WorkflowAgent(
    id: plannerAgentId,
    name: plannerAgentName,
    stepKind: node.StepKind.agent,
    kind: node.AgentKind.claudeCode,
    task: plannerAgentTask,
    runsOn: const node.AnyFreeRunner(),
    skills: const <SkillId>[],
    usesAutomaticSkills: false,
    approvalPolicy: node.ApprovalPolicy.neverAsk,
    position: node.CanvasPosition(horizontal: 0, vertical: 0),
  );
  final node.CreateWorkflowCommand command = node.CreateWorkflowCommand(
    workspaceId: stack.homeWorkspaceId,
    workflowName: workflowName,
    availability: const node.AllWorkspaces(),
    agents: <node.WorkflowAgent>[planner],
    connections: const <node.AgentConnection>[],
  );
  return askNode(tester, () => stack.channel.execute(command));
}

Future<List<node.WorkflowView>> fetchWorkflowViews(RealStack stack) {
  return stack.channel.execute(
    node.ListWorkflowsCommand(workspaceId: stack.homeWorkspaceId),
  );
}

Future<node.WorkflowView> fetchWorkflowView(
  RealStack stack,
  WorkflowId workflowId,
) async {
  final List<node.WorkflowView> views = await fetchWorkflowViews(stack);
  for (final node.WorkflowView view in views) {
    if (view.workflow.id == workflowId) {
      return view;
    }
  }
  throw TestFailure('The node does not list workflow $workflowId');
}

Future<bool> hasSignatureState(
  RealStack stack, {
  required WorkflowId workflowId,
  required node.SignatureState state,
}) async {
  final node.WorkflowView view = await fetchWorkflowView(stack, workflowId);
  return view.signatureState == state;
}

Future<node.WorkflowView> signWorkflowOnNode(
  WidgetTester tester, {
  required RealStack stack,
  required node.WorkflowView shown,
}) {
  return askNode(
    tester,
    () => stack.channel.execute(
      node.SignWorkflowCommand(
        workflowId: shown.workflow.id,
        fingerprint: shown.fingerprint,
      ),
    ),
  );
}

node.WorkflowAgent findNodeAgentNamed(
  node.Workflow workflow,
  String agentName,
) {
  for (final node.WorkflowAgent agent in workflow.agents) {
    if (agent.name == agentName) {
      return agent;
    }
  }
  throw TestFailure('Workflow ${workflow.name} has no agent $agentName');
}

node.WorkflowAgent _rewriteTask(node.WorkflowAgent agent, String task) {
  return node.WorkflowAgent(
    stepKind: node.StepKind.agent,
    id: agent.id,
    name: agent.name,
    kind: agent.kind,
    task: task,
    runsOn: agent.runsOn,
    skills: agent.skills,
    usesAutomaticSkills: agent.usesAutomaticSkills,
    approvalPolicy: agent.approvalPolicy,
    position: agent.position,
  );
}

Future<node.WorkflowView> saveAgentTaskOnNode(
  WidgetTester tester, {
  required RealStack stack,
  required node.Workflow workflow,
  required String agentName,
  required String task,
}) {
  final List<node.WorkflowAgent> rewrittenAgents = <node.WorkflowAgent>[
    for (final node.WorkflowAgent agent in workflow.agents)
      if (agent.name == agentName) _rewriteTask(agent, task) else agent,
  ];
  final node.Workflow changedWorkflow = node.Workflow(
    id: workflow.id,
    name: workflow.name,
    availability: workflow.availability,
    agents: rewrittenAgents,
    connections: workflow.connections,
    signature: null,
  );
  return askNode(
    tester,
    () => stack.channel.execute(
      node.SaveWorkflowCommand(
        workspaceId: stack.homeWorkspaceId,
        workflow: changedWorkflow,
      ),
    ),
  );
}
