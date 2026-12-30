import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';

import '../../../../support/fakes.dart';
import '../../../../support/fixed_clock.dart';
import '../../../../support/gallery/gallery_identifiers.dart';
import '../../../../support/gallery/gallery_moments.dart';
import '../../../../support/random_branching_workflows.dart';

const String sampleSignedDocument = 'name: sample\nsteps: signed\n';
const String sampleChangedDocument = 'name: sample\nsteps: changed\n';
const List<int> _sampleSignatureBytes = <int>[4, 2];
const int _largestSeededCount = 4;

FakeWorkflowRepository buildWorkflowRepositoryIn({
  required List<Workflow> workflows,
  required List<WorkflowChange> changes,
  required WorkspaceRepository workspaceRepository,
}) {
  return FakeWorkflowRepository(
    workflows: workflows,
    changes: changes,
    clock: FixedClock(galleryNow),
    currentDeviceId: GalleryDeviceIds.airLaptop,
    workspaceRepository: workspaceRepository,
  );
}

WorkflowSignature buildSampleSignature() {
  return WorkflowSignature(
    signedBy: GalleryDeviceIds.macStudio,
    signature: _sampleSignatureBytes,
    signedDocument: sampleSignedDocument,
    signedAt: galleryDaysAgo(1),
  );
}

WorkflowChange buildSampleChange(WorkflowId workflowId) {
  return WorkflowChange(
    workflowId: workflowId,
    changedBy: GalleryDeviceIds.macStudio,
    changedAt: galleryDaysAgo(1),
    summary: 'Sample change',
    differences: const <WorkflowDifference>[],
    signedDocument: sampleSignedDocument,
    changedDocument: sampleChangedDocument,
    signedVersionRuns: true,
  );
}

Workflow randomValidWorkflow(
  Random random, {
  required int index,
  required WorkflowSignature? signature,
}) {
  Workflow graph = randomBranchingWorkflow(random);
  while (graph.agents.isEmpty) {
    graph = randomBranchingWorkflow(random);
  }

  return Workflow(
    id: WorkflowId('seeded-workflow-$index'),
    name: 'seeded-$index',
    availability: graph.availability,
    agents: graph.agents,
    connections: graph.connections,
    signature: signature,
  );
}

List<Workflow> randomSeededWorkflows(Random random) {
  final int count = random.nextInt(_largestSeededCount + 1);
  final List<Workflow> workflows = <Workflow>[];

  for (int index = 0; index < count; index += 1) {
    final WorkflowSignature? signature = random.nextBool()
        ? buildSampleSignature()
        : null;
    workflows.add(
      randomValidWorkflow(random, index: index, signature: signature),
    );
  }
  return workflows;
}
