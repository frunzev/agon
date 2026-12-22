import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder/workflow_change_chat.dart';

import '../../support/random_inputs.dart';

const WorkflowId changeChatWorkflowId = GalleryWorkflowIds.featurePipeline;

final class RecordedChange {
  const RecordedChange({
    required this.workflowId,
    required this.request,
    required this.agent,
  });

  final WorkflowId workflowId;
  final String request;
  final AgentKind agent;
}

final class ScriptedChanges {
  final List<RecordedChange> recordedChanges = <RecordedChange>[];
  final List<Completer<Workflow>> pendingAnswers = <Completer<Workflow>>[];

  Future<Workflow> changeWorkflow(
    WorkflowId workflowId,
    String request,
    AgentKind agent,
  ) {
    recordedChanges.add(
      RecordedChange(workflowId: workflowId, request: request, agent: agent),
    );
    final Completer<Workflow> answer = Completer<Workflow>();
    pendingAnswers.add(answer);
    return answer.future;
  }
}

WorkflowChangeChat openChat({
  required ScriptedChanges changes,
  required String greeting,
}) {
  return WorkflowChangeChat(
    workflowId: changeChatWorkflowId,
    greeting: greeting,
    changeWorkflow: changes.changeWorkflow,
  );
}

String randomRequest(Random random) {
  return 'add ${randomWordPhrase(random)} step';
}

Workflow emptyWorkflow() {
  return Workflow(
    id: changeChatWorkflowId,
    name: 'flow',
    availability: const AllWorkspaces(),
    agents: const <WorkflowAgent>[],
    connections: const <AgentConnection>[],
    signature: null,
  );
}

List<String> readTexts(WorkflowChangeChat chat) {
  final List<String> texts = <String>[];
  for (final WorkflowChatMessage message in chat.messages) {
    texts.add(message.text);
  }
  return texts;
}
