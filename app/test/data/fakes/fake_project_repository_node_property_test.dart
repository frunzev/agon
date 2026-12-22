import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/node_backed/mapping.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

import '../../support/random_inputs.dart';
import '../../support/sample_records.dart';
import '../node_backed/support/node_backed_harness.dart';
import '../node_backed/support/simulated_catalog_node.dart';
import 'support/operation_agreement_tests.dart';
import 'support/project_inputs.dart';
import 'support/project_twins.dart';
import 'support/seeded_catalog_nodes.dart';
import 'support/twin_refusals.dart';
import 'support/twin_step_sequences.dart';

const String _typePrefix = 'test_fake_project_repository';
const int _sequenceIterations = 40;
const int _longestSequence = 10;
const int _largestSeededCount = 3;

typedef _Pair = ({
  FakeProjectRepository fake,
  NodeBackedProjectRepository nodeBacked,
});

bool _isProjectRefusal(Object error) {
  return error is StateError ||
      error is ArgumentError ||
      error is RecordNotFound;
}

String _describeRepository(Repository repository) {
  final String access = repository.agentAccess.name;
  return '${repository.address} ${repository.defaultBranch} $access';
}

String _describeProject(Project project) {
  final List<String> repositories = <String>[
    for (final Repository repository in project.repositories)
      _describeRepository(repository),
  ];
  return '${project.name} ${project.approvalPolicy} $repositories';
}

List<String> _describeListing(ProjectRepository repository) {
  return <String>[
    for (final Project project in repository.listProjects(harnessWorkspaceId))
      _describeProject(project),
  ];
}

void _seedProject(Random random, SimulatedCatalogNode simulated, int index) {
  simulated.projects.add(<String, Object?>{
    'id': simulated.nextIdentifier('project'),
    'workspace_id': harnessWorkspaceId.value,
    'name': 'seeded-$index',
    'repositories': <Object?>[
      for (final Repository repository in randomDistinctRepositories(random))
        mapRepositoryToNode(repository).toJson(),
    ],
    'approval_policy': null,
  });
}

Future<_Pair> _buildPair(Random random) {
  final SimulatedCatalogNode simulated = seedSimulatedCatalog(
    random,
    largestSeededCount: _largestSeededCount,
    seedRecord: _seedProject,
  );
  return loadProjectTwin(simulated);
}

String _pickAddress(Random random, Project? project) {
  if (project == null || project.repositories.isEmpty || random.nextBool()) {
    return randomCanonicalAddress(random);
  }
  return pickOne(random, project.repositories).address;
}

enum _Operation {
  createProject('create_project'),
  addRepository('add_repository'),
  removeRepository('remove_repository'),
  deleteProject('delete_project');

  _Operation(this.methodName);

  final String methodName;
}

typedef _PlannedStep = ({
  _Operation operation,
  int at,
  ProjectDraft draft,
  Repository repository,
  String? removedAddress,
});

_PlannedStep _planStep(Random random, _Pair pair, _Operation focus) {
  final List<Project> listed = pair.nodeBacked.listProjects(
    harnessWorkspaceId,
  );
  final int at = random.nextInt(listed.length + 1);
  final Project? picked = at < listed.length ? listed[at] : null;
  final bool hasRepositories =
      picked != null && picked.repositories.isNotEmpty;
  final String? removedAddress = hasRepositories
      ? pickOne(random, picked.repositories).address
      : null;
  final ProjectDraft draft = ProjectDraft(
    workspaceId: harnessWorkspaceId,
    name: pickOne(random, <String>[
      'project-${random.nextInt(100)}',
      randomWordPhrase(random),
    ]),
    repositories: randomDistinctRepositories(random),
    approvalPolicy: pickOne(random, inheritableApprovalPolicies),
  );
  final _Operation operation = random.nextInt(3) == 0
      ? _Operation.createProject
      : focus;
  return (
    operation: operation,
    at: at,
    draft: draft,
    repository: randomRepositoryAt(random, _pickAddress(random, picked)),
    removedAddress: removedAddress,
  );
}

Future<Object?> _applyStep(ProjectRepository target, _PlannedStep step) {
  final ProjectId projectId = pickListedProjectId(target, step.at);
  final String? removedAddress = step.removedAddress;
  return switch (step.operation) {
    _Operation.createProject => target.createProject(step.draft),
    _Operation.addRepository => target.addRepository(
      projectId,
      step.repository,
    ),
    _Operation.removeRepository when removedAddress != null =>
      target.removeRepository(projectId, removedAddress),
    _Operation.removeRepository => target.addRepository(
      projectId,
      step.repository,
    ),
    _Operation.deleteProject => target.deleteProject(projectId),
  };
}

Future<void> _runStepOnBoth(
  Random random,
  _Pair pair,
  _Operation focus,
) async {
  final _PlannedStep step = _planStep(random, pair, focus);

  await expectBothRefuseAlike<ProjectRepository>(
    apply: (ProjectRepository target) => _applyStep(target, step),
    fake: pair.fake,
    nodeBacked: pair.nodeBacked,
    isRefusal: _isProjectRefusal,
    reason: '$step',
  );
  expect(
    _describeListing(pair.fake),
    unorderedEquals(_describeListing(pair.nodeBacked)),
  );
}

const TwinSequences<_Pair> _sequences = TwinSequences<_Pair>(
  sequenceCount: _sequenceIterations,
  longestSequence: _longestSequence,
  buildPair: _buildPair,
);

void main() {
  testEachOperationAgreesWithNodeBacked<
    FakeProjectRepository,
    NodeBackedProjectRepository,
    _Operation
  >(
    typePrefix: _typePrefix,
    operations: _Operation.values,
    firstSeed: 65901,
    methodNameOf: (_Operation operation) => operation.methodName,
    sequences: _sequences,
    runStep: _runStepOnBoth,
  );
}
