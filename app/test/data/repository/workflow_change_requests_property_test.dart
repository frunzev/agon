import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/data/repository/workflow_change_requests.dart';
import 'package:agent_orchestration/data/rules/unicode_white_space.dart';

import '../../support/random_inputs.dart';
import '../../support/random_workflows.dart';

typedef _AppliedChange = ({
  Workflow workflow,
  String request,
  AgentKind agent,
});

const List<String> _blankRequests = <String>['', ' ', '\t\n', '  '];
const WorkflowId _unknownWorkflowId = WorkflowId('unknown-workflow');

final class _RecordingWorkflowChanges {
  _RecordingWorkflowChanges(this.workflow);

  final Workflow workflow;
  final List<_AppliedChange> appliedChanges = <_AppliedChange>[];

  Future<Workflow> changeWorkflow(
    WorkflowId workflowId,
    String request,
    AgentKind agent,
  ) {
    return changeWorkflowAfterChecks(
      workflowId: workflowId,
      request: request,
      agent: agent,
      findWorkflow: _findWorkflow,
      applyChange: _recordChange,
    );
  }

  Workflow _findWorkflow(WorkflowId workflowId) {
    if (workflowId != workflow.id) {
      throw RecordNotFound(kind: 'workflow', identifier: workflowId.value);
    }
    return workflow;
  }

  Future<Workflow> _recordChange(
    Workflow foundWorkflow,
    String trimmedRequest,
    AgentKind agent,
  ) async {
    appliedChanges.add((
      workflow: foundWorkflow,
      request: trimmedRequest,
      agent: agent,
    ));
    return foundWorkflow;
  }
}

String _randomFilledRequest(Random random) {
  final String padding = pickOne(random, _blankRequests);
  return '$padding${randomWordPhrase(random)} change$padding';
}

void main() {
  test('test_change_workflow_after_checks_property_refuses_blank_requests_'
      'first', () async {
    final Random random = seededRandom(9315);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomAcyclicWorkflow(random);
      final _RecordingWorkflowChanges changes = _RecordingWorkflowChanges(
        workflow,
      );
      final WorkflowId workflowId = random.nextBool()
          ? workflow.id
          : _unknownWorkflowId;
      final String request = pickOne(random, _blankRequests);
      final AgentKind agent = pickOne(random, AgentKind.values);

      await expectLater(
        changes.changeWorkflow(workflowId, request, agent),
        throwsA(isA<PeopleFacingRefusal>()),
      );
      expect(changes.appliedChanges, isEmpty);
    }
  });

  test('test_change_workflow_after_checks_property_applies_trimmed_request_'
      'once', () async {
    final Random random = seededRandom(9316);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomAcyclicWorkflow(random);
      final _RecordingWorkflowChanges changes = _RecordingWorkflowChanges(
        workflow,
      );
      final String request = _randomFilledRequest(random);
      final AgentKind agent = pickOne(random, AgentKind.values);

      if (random.nextBool()) {
        await expectLater(
          changes.changeWorkflow(_unknownWorkflowId, request, agent),
          throwsA(isA<RecordNotFound>()),
        );
        expect(changes.appliedChanges, isEmpty);
        continue;
      }

      final Workflow changed = await changes.changeWorkflow(
        workflow.id,
        request,
        agent,
      );

      expect(changed, same(workflow));
      expect(changes.appliedChanges, hasLength(1));
      final _AppliedChange applied = changes.appliedChanges.single;
      expect(applied.workflow, same(workflow));
      expect(applied.request, trimUnicodeWhiteSpace(request));
      expect(applied.agent, agent);
    }
  });
}
