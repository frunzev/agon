import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

import '../../support/people_facing_refusal_matchers.dart';
import '../../support/random_inputs.dart';
import '../../support/workflow_repositories.dart';
import 'support/sound_workflows.dart';

void main() {
  test('test_change_workflow_property_adds_one_connected_agent', () async {
    final Random random = seededRandom(8402);
    final FakeWorkflowRepository repository = buildGalleryWorkflowRepository();

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = pickOne(random, repository.listWorkflows());
      final String request = 'add ${randomWordPhrase(random)} step';
      final Workflow changed = await repository.changeWorkflow(
        workflow.id,
        '  $request  ',
        pickOne(random, AgentKind.values),
      );
      final WorkflowAgent added = changed.agents.last;

      expect(changed.agents.length, workflow.agents.length + 1);
      expect(added.task, request);
      expect(added.kind, isNotNull);
      for (final WorkflowAgent agent in workflow.agents) {
        final bool feedsNothing = workflow.connections.every(
          (AgentConnection connection) => connection.from != agent.id,
        );
        expect(
          changed.connections.contains(
            AgentConnection(
              from: agent.id,
              to: added.id,
              condition: null,
              roundLimit: null,
            ),
          ),
          feedsNothing,
        );
      }
      expect(
        repository.findWorkflow(workflow.id).agents.length,
        changed.agents.length,
      );
    }
    expectSoundWorkflows(repository);
    await expectLater(
      repository.changeWorkflow(
        GalleryWorkflowIds.release,
        ' ',
        AgentKind.claudeCode,
      ),
      throwsPeopleFacingRefusal,
    );
  });

  test(
    'test_fill_agent_settings_property_fills_only_what_is_missing',
    () async {
      final Random random = seededRandom(8403);
      final FakeWorkflowRepository repository =
          buildGalleryWorkflowRepository();

      for (int i = 0; i < propertyIterations; i += 1) {
        final Workflow workflow = pickOne(random, repository.listWorkflows());
        final WorkflowAgent blank = workflow.agents.first.copyWith(task: '');
        await repository.saveWorkflow(
          workflow.withGraph(
            agents: <WorkflowAgent>[blank, ...workflow.agents.skip(1)],
            connections: workflow.connections,
          ),
        );
        final WorkflowAgent agent = pickOne(
          random,
          repository.findWorkflow(workflow.id).agents,
        );
        final Workflow filled = await repository.fillAgentSettings(
          workflow.id,
          agent.id,
        );
        final WorkflowAgent result = filled.findAgent(agent.id);

        expect(result.kind, agent.kind ?? AgentKind.claudeCode);
        expect(result.task, isNotEmpty);
        if (agent.task.isNotEmpty) {
          expect(result.task, agent.task);
        }
        expect(result.name, agent.name);
        expect(result.runsOn, agent.runsOn);
        expect(result.position.vertical, agent.position.vertical);
      }
    },
  );

  test(
    'test_change_workflow_property_agent_choice_keeps_the_change',
    () async {
      final Random random = seededRandom(8410);

      for (int i = 0; i < propertyIterations; i += 1) {
        final String request = 'add ${randomWordPhrase(random)} step';
        final List<int> agentCounts = <int>[];

        for (final AgentKind agent in AgentKind.values) {
          final FakeWorkflowRepository repository =
              buildGalleryWorkflowRepository();
          final Workflow changed = await repository.changeWorkflow(
            GalleryWorkflowIds.release,
            request,
            agent,
          );
          agentCounts.add(changed.agents.length);
          expect(changed.agents.last.task, request);
        }

        expect(agentCounts.toSet(), hasLength(1));
      }
    },
  );

  test('test_change_workflow_property_refuses_every_blank_request', () async {
    final Random random = seededRandom(8411);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeWorkflowRepository repository =
          buildGalleryWorkflowRepository();
      final Workflow before = repository.findWorkflow(
        GalleryWorkflowIds.release,
      );
      final String blank = ' ' * random.nextInt(6);

      await expectLater(
        repository.changeWorkflow(
          GalleryWorkflowIds.release,
          blank,
          pickOne(random, AgentKind.values),
        ),
        throwsPeopleFacingRefusal,
      );

      expect(repository.findWorkflow(GalleryWorkflowIds.release), before);
    }
  });
}
