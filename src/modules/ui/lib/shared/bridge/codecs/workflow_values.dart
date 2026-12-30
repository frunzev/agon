import 'package:agent_orchestration/shared/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/agent_subscription_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/step_limits.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

export 'package:agent_orchestration/shared/data/models/workflow.dart'
    show
        AgentConnection,
        AgentKind,
        CanvasPosition,
        StepKind,
        Workflow,
        WorkflowAgent,
        WorkflowSignature;

CanvasPosition decodeCanvasPosition(Object? json) {
  final JsonObject fields = decodeObject(json);
  return CanvasPosition(
    horizontal: readField(fields, 'horizontal', decodeNumber),
    vertical: readField(fields, 'vertical', decodeNumber),
  );
}

JsonObject encodeCanvasPosition(CanvasPosition position) {
  return <String, Object?>{
    'horizontal': position.horizontal,
    'vertical': position.vertical,
  };
}

StepLimits decodeStepLimits(Object? json) {
  final JsonObject fields = decodeObject(json);
  return StepLimits(
    timeLimitSeconds: readOptionalField(
      fields,
      'time_limit_seconds',
      decodeCount,
    ),
    allowedHosts: readListFieldWhenPresent(
      fields,
      'allowed_hosts',
      decodeText,
    ),
  );
}

JsonObject encodeStepLimits(StepLimits limits) {
  return <String, Object?>{
    'time_limit_seconds': limits.timeLimitSeconds,
    'allowed_hosts': limits.allowedHosts,
  };
}

WorkflowAgent decodeWorkflowAgent(Object? json) {
  final JsonObject fields = decodeObject(json);
  final StepKind? sentStepKind = readOptionalField(
    fields,
    'step_kind',
    StepKind.decode,
  );

  return WorkflowAgent(
    id: readField(fields, 'id', decodeWorkflowAgentId),
    name: readField(fields, 'name', decodeText),
    stepKind: sentStepKind ?? StepKind.agent,
    kind: readOptionalField(fields, 'kind', AgentKind.decode),
    task: readField(fields, 'task', decodeText),
    runsOn: readField(fields, 'runs_on', decodeRunnerTarget),
    skills: readListField(fields, 'skills', decodeSkillId),
    usesAutomaticSkills: readField(
      fields,
      'uses_automatic_skills',
      decodeFlag,
    ),
    approvalPolicy: readOptionalField(
      fields,
      'approval_policy',
      ApprovalPolicy.decode,
    ),
    position: readField(fields, 'position', decodeCanvasPosition),
    subscriptionNumber: readSubscriptionNumber(fields),
    model: readAgentModel(fields),
    effort: readAgentEffort(fields),
    limits:
        readOptionalField(fields, 'limits', decodeStepLimits) ??
        const StepLimits.none(),
  );
}

JsonObject encodeWorkflowAgent(WorkflowAgent agent) {
  return <String, Object?>{
    'id': agent.id.value,
    'name': agent.name,
    'step_kind': agent.stepKind.wireName,
    'kind': agent.kind?.wireName,
    'task': agent.task,
    'runs_on': encodeRunnerTarget(agent.runsOn),
    'skills': agent.skills,
    'uses_automatic_skills': agent.usesAutomaticSkills,
    'approval_policy': agent.approvalPolicy?.wireName,
    'position': encodeCanvasPosition(agent.position),
    'limits': encodeStepLimits(agent.limits),
    ...writeSubscriptionNumber(agent.subscriptionNumber),
    ...writeModelAndEffort(agent.model, agent.effort),
  };
}

AgentConnection decodeAgentConnection(Object? json) {
  final JsonObject fields = decodeObject(json);
  return AgentConnection(
    from: readField(fields, 'from', decodeWorkflowAgentId),
    to: readField(fields, 'to', decodeWorkflowAgentId),
    condition: readOptionalField(fields, 'condition', decodeText),
    roundLimit: readOptionalField(fields, 'round_limit', decodeCount),
  );
}

JsonObject encodeAgentConnection(AgentConnection connection) {
  return <String, Object?>{
    'from': connection.from.value,
    'to': connection.to.value,
    'condition': connection.condition,
    'round_limit': connection.roundLimit,
  };
}

WorkflowSignature decodeWorkflowSignature(Object? json) {
  final JsonObject fields = decodeObject(json);
  return WorkflowSignature(
    signedBy: readField(fields, 'signed_by', decodeDeviceId),
    signature: readListField(fields, 'signature', decodeByte),
    signedDocument: readField(fields, 'signed_document', decodeText),
    signedAt: null,
  );
}

JsonObject encodeWorkflowSignature(WorkflowSignature signature) {
  return <String, Object?>{
    'signed_by': signature.signedBy.value,
    'signature': signature.signature,
    'signed_document': signature.signedDocument,
  };
}

Workflow decodeWorkflow(Object? json) {
  final JsonObject fields = decodeObject(json);
  return Workflow(
    id: readField(fields, 'id', decodeWorkflowId),
    name: readField(fields, 'name', decodeText),
    availability: readField(fields, 'availability', decodeWorkspaceScope),
    agents: readListField(fields, 'agents', decodeWorkflowAgent),
    connections: readListField(fields, 'connections', decodeAgentConnection),
    signature: readOptionalField(fields, 'signature', decodeWorkflowSignature),
  );
}

JsonObject encodeWorkflow(Workflow workflow) {
  final WorkflowSignature? signature = workflow.signature;
  return <String, Object?>{
    'id': workflow.id.value,
    'name': workflow.name,
    'availability': encodeWorkspaceScope(workflow.availability),
    'agents': encodeEach(workflow.agents, encodeWorkflowAgent),
    'connections': encodeEach(workflow.connections, encodeAgentConnection),
    'signature': signature == null ? null : encodeWorkflowSignature(signature),
  };
}
