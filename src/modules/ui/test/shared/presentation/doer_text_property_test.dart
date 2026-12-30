import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/presentation/doer_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../bridge/support/hostile_texts.dart';
import '../bridge/support/node_json_primitives.dart';

const int _largestWorkflowCount = 6;

Workflow _workflowNamed(WorkflowId id, String name) {
  return Workflow(
    id: id,
    name: name,
    availability: const AllWorkspaces(),
    agents: const <WorkflowAgent>[],
    connections: const <AgentConnection>[],
    signature: null,
  );
}

List<Workflow> _randomWorkflows(Random random) {
  final int count = random.nextInt(_largestWorkflowCount + 1);
  return <Workflow>[
    for (int i = 0; i < count; i += 1)
      _workflowNamed(
        WorkflowId('workflow-$i-${randomUuidText(random)}'),
        randomHostileText(random),
      ),
  ];
}

WorkflowId _unknownWorkflowId(Random random) {
  return WorkflowId('missing-${randomHostileText(random)}');
}

typedef _WantedWorkflowCheck = void Function(
  List<Workflow> workflows,
  Workflow wanted,
);

void _checkEachWantedWorkflow({
  required int seed,
  required _WantedWorkflowCheck check,
}) {
  final Random random = seededRandom(seed);

  for (int i = 0; i < propertyIterations; i += 1) {
    final List<Workflow> workflows = _randomWorkflows(random);
    if (workflows.isEmpty) {
      continue;
    }
    final Workflow wanted = pickOne(random, workflows);
    check(workflows, wanted);
  }
}

void _expectTheMatchingWorkflowFound(
  List<Workflow> workflows,
  Workflow wanted,
) {
  final Workflow? found = findWorkflowForDoer(
    WorkflowDoer(wanted.id),
    workflows,
  );

  expect(identical(found, wanted), isTrue);
}

void _expectWorkflowNameKeptAfterPrefix(
  List<Workflow> workflows,
  Workflow wanted,
) {
  final String label = describeDoer(WorkflowDoer(wanted.id), workflows);

  expect(label, 'workflow ${wanted.name}');
}

void main() {
  test('test_find_workflow_for_doer_property_returns_the_matching_one', () {
    _checkEachWantedWorkflow(
      seed: 97291,
      check: _expectTheMatchingWorkflowFound,
    );
  });

  test('test_find_workflow_for_doer_property_one_agent_needs_no_list', () {
    final Random random = seededRandom(97292);

    for (int i = 0; i < propertyIterations; i += 1) {
      final OneAgentDoer doer = OneAgentDoer(
        pickOne(random, AgentKind.values),
      );

      expect(findWorkflowForDoer(doer, const <Workflow>[]), isNull);
      expect(findWorkflowForDoer(doer, _randomWorkflows(random)), isNull);
    }
  });

  test('test_find_workflow_for_doer_property_a_gone_workflow_is_none', () {
    final Random random = seededRandom(97293);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowDoer doer = WorkflowDoer(_unknownWorkflowId(random));

      expect(findWorkflowForDoer(doer, _randomWorkflows(random)), isNull);
    }
  });

  test('test_describe_doer_property_agents_shown_by_plain_label', () {
    final Set<String> labels = <String>{};

    for (final AgentKind agent in AgentKind.values) {
      final String label = describeDoer(
        OneAgentDoer(agent),
        const <Workflow>[],
      );

      expect(label.trim(), isNotEmpty);
      expect(label, isNot(contains(agent.name)), reason: label);
      labels.add(label);
    }

    expect(labels.length, AgentKind.values.length);
  });

  test('test_describe_doer_property_workflow_name_kept_after_prefix', () {
    _checkEachWantedWorkflow(
      seed: 97294,
      check: _expectWorkflowNameKeptAfterPrefix,
    );
  });

  test('test_describe_doer_property_a_gone_workflow_is_told', () {
    final Random random = seededRandom(97295);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowDoer doer = WorkflowDoer(_unknownWorkflowId(random));

      expect(describeDoer(doer, _randomWorkflows(random)), 'missing workflow');
    }
  });
}
