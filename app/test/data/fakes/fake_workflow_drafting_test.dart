import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/models/workflow_draft.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/data/rules/naming.dart';

import '../../support/random_inputs.dart';
import '../../support/workflow_repositories.dart';
import 'support/sound_workflows.dart';

WorkflowDraft _randomDraft(Random random) {
  return WorkflowDraft(
    description: 'Plan ${randomWordPhrase(random)} then ship.',
  );
}

bool _isAvailableSomewhere(WorkspaceScope availability) {
  return switch (availability) {
    AllWorkspaces() => true,
    OnlyWorkspaces(:final List<WorkspaceId> workspaces) =>
      workspaces.isNotEmpty,
  };
}

List<String> _listNames(FakeWorkflowRepository repository) {
  return <String>[
    for (final Workflow workflow in repository.listWorkflows()) workflow.name,
  ];
}

void main() {
  test('test_draft_workflow_property_agents_arrive_one_by_one', () async {
    final Random random = seededRandom(8401);

    for (int i = 0; i < 20; i += 1) {
      final FakeWorkflowRepository repository =
          buildGalleryWorkflowRepository();
      final WorkflowDraft draft = _randomDraft(random);
      final List<String> namesBefore = _listNames(repository);
      final List<WorkflowDraftProgress> steps = await repository
          .draftWorkflow(draft)
          .toList();
      final Workflow drafted = steps.last.workflow;

      for (int index = 0; index < steps.length; index += 1) {
        final WorkflowDraftProgress step = steps[index];
        expect(step.workflow.agents.length, index);
        expect(
          step.workflow.agents.length + step.pendingAgents.length,
          drafted.agents.length,
        );
        expect(step.isFinished, index == steps.length - 1);
        expect(step.drafterKind, AgentKind.claudeCode);
        expect(step.drafterDeviceId, GalleryDeviceIds.officeServer);
      }
      expect(describeNameProblem(drafted.name), isNull);
      expect(namesBefore, isNot(contains(drafted.name)));
      expect(_isAvailableSomewhere(drafted.availability), isTrue);
      expect(drafted.signature, isNull);
      expect(drafted.agents.length, 5);
      expect(repository.findWorkflow(drafted.id).name, drafted.name);
      expectSoundWorkflows(repository);
    }
  });

  test('test_draft_workflow_property_agent_picks_a_free_name', () async {
    final Random random = seededRandom(8405);
    final FakeWorkflowRepository repository = buildGalleryWorkflowRepository();

    for (int i = 0; i < 6; i += 1) {
      final List<String> namesBefore = _listNames(repository);
      final List<WorkflowDraftProgress> steps = await repository
          .draftWorkflow(_randomDraft(random))
          .toList();
      final String draftedName = steps.last.workflow.name;

      expect(namesBefore, isNot(contains(draftedName)));
      expect(_listNames(repository), contains(draftedName));
    }
  });

  test(
    'test_draft_workflow_property_blank_words_are_a_stream_error',
    () async {
      final Random random = seededRandom(8406);
      final FakeWorkflowRepository repository =
          buildGalleryWorkflowRepository();

      for (int i = 0; i < 6; i += 1) {
        final String blank = pickOne(random, <String>['', ' ', '\n\t ']);

        await expectLater(
          repository.draftWorkflow(WorkflowDraft(description: blank)),
          emitsError(isA<PeopleFacingRefusal>()),
        );
      }
    },
  );

  test('test_stop_drafting_property_stopped_draft_is_never_saved', () async {
    final Random random = seededRandom(8404);

    for (int i = 0; i < 20; i += 1) {
      final FakeWorkflowRepository repository =
          buildGalleryWorkflowRepository();
      final WorkflowDraft draft = _randomDraft(random);
      final int workflowsBefore = repository.listWorkflows().length;
      final int stepsBeforeStop = random.nextInt(5);
      final List<WorkflowDraftProgress> steps = <WorkflowDraftProgress>[];
      final Future<void> drafting = repository
          .draftWorkflow(draft)
          .forEach(steps.add);
      await Future<void>.delayed(Duration.zero);
      while (steps.length < stepsBeforeStop) {
        await Future<void>.delayed(Duration.zero);
      }

      await repository.stopDrafting(draft);
      await drafting;

      expect(
        steps.any((WorkflowDraftProgress step) => step.isFinished),
        isFalse,
      );
      expect(repository.listWorkflows(), hasLength(workflowsBefore));
      await expectLater(repository.stopDrafting(draft), throwsStateError);
    }
  });
}
