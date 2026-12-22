import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

import '../../support/random_inputs.dart';
import '../node_backed/support/node_backed_harness.dart';
import '../node_backed/support/simulated_catalog_node.dart';
import 'support/project_inputs.dart';
import 'support/project_twins.dart';
import 'support/twin_step_sequences.dart';

const int _sequenceIterations = 40;
const int _longestSequence = 10;
const String _acceptedKind = 'accepted';
const String _nodeRefusalKind = 'node';
const String _missingRecordKind = 'missing';
const String _localRefusalKind = 'refused';
const Set<String> _everyKind = <String>{
  _acceptedKind,
  _nodeRefusalKind,
  _missingRecordKind,
  _localRefusalKind,
};

enum _Step { addRepository, removeRepository, createProject }

typedef _Pair = ({
  FakeProjectRepository fake,
  NodeBackedProjectRepository nodeBacked,
});

typedef _PlannedStep = ({
  _Step step,
  int at,
  String address,
  ProjectDraft draft,
});

String _describeAccepted(Object? outcome) => _acceptedKind;

bool _isRefusal(Object problem) {
  return problem is StateError ||
      problem is ArgumentError ||
      problem is RecordNotFound;
}

String _describeRefusal(Object problem) {
  if (problem is AppServerRefusal) {
    return '$_nodeRefusalKind ${problem.status} ${problem.message}';
  }
  if (problem is RecordNotFound) {
    return '$_missingRecordKind ${problem.kind} ${problem.identifier}';
  }
  return _localRefusalKind;
}

Future<String> _observe(Future<Object?> Function() action) {
  final Future<String> accepted = action().then(_describeAccepted);
  return accepted.catchError(_describeRefusal, test: _isRefusal);
}

String _readKind(String outcome) => outcome.split(' ').first;

List<String> _describeListing(ProjectRepository repository) {
  return <String>[
    for (final Project project in repository.listProjects(harnessWorkspaceId))
      '${project.name} ${listAddresses(project)}',
  ];
}

Future<_Pair> _buildPair() {
  return loadProjectTwin(SimulatedCatalogNode(hasAccount: true));
}

String _pickAddress(Random random, List<Project> listed, int at) {
  final bool hasProject = at < listed.length;
  final int choice = random.nextInt(4);
  if (hasProject && listed[at].repositories.isNotEmpty && choice < 2) {
    final String listedAddress = pickOne(
      random,
      listed[at].repositories,
    ).address;
    return spellAddressDifferently(random, listedAddress);
  }
  if (choice == 2) {
    return randomText(random);
  }
  return spellAddressDifferently(random, randomCanonicalAddress(random));
}

_PlannedStep _planStep(Random random, _Pair pair) {
  final List<Project> listed = pair.nodeBacked.listProjects(
    harnessWorkspaceId,
  );
  final int at = random.nextInt(listed.length + 1);
  final List<Repository> repositories = <Repository>[
    for (final Repository repository in randomDistinctRepositories(random))
      randomRepositoryAt(
        random,
        spellAddressDifferently(random, repository.address),
      ),
  ];
  return (
    step: pickOne(random, _Step.values),
    at: at,
    address: _pickAddress(random, listed, at),
    draft: ProjectDraft(
      workspaceId: harnessWorkspaceId,
      name: 'project-${random.nextInt(1000)}',
      repositories: repositories,
      approvalPolicy: null,
    ),
  );
}

Future<Object?> _apply(ProjectRepository target, _PlannedStep planned) {
  final ProjectId projectId = pickListedProjectId(target, planned.at);
  return switch (planned.step) {
    _Step.addRepository => target.addRepository(
      projectId,
      Repository(
        address: planned.address,
        defaultBranch: 'main',
        agentAccess: AgentAccess.values.first,
      ),
    ),
    _Step.removeRepository => target.removeRepository(
      projectId,
      planned.address,
    ),
    _Step.createProject => target.createProject(planned.draft),
  };
}

Future<void> _applyOnBothRecordingKind(
  Random random,
  _Pair pair,
  Set<String> seenKinds,
) async {
  final _PlannedStep planned = _planStep(random, pair);

  final String fakeOutcome = await _observe(() => _apply(pair.fake, planned));
  final String nodeOutcome = await _observe(
    () => _apply(pair.nodeBacked, planned),
  );
  seenKinds.add(_readKind(nodeOutcome));

  expect(fakeOutcome, nodeOutcome, reason: '$planned');
  expect(
    _describeListing(pair.fake),
    orderedEquals(_describeListing(pair.nodeBacked)),
  );
}

void _disposeNodeBacked(Random random, _Pair pair) {
  pair.nodeBacked.dispose();
}

final TwinSequences<_Pair> _sequences = TwinSequences<_Pair>(
  sequenceCount: _sequenceIterations,
  longestSequence: _longestSequence,
  buildPair: (Random random) => _buildPair(),
);

void main() {
  test('test_fake_project_repository_remove_repository_property_agrees_'
      'with_the_node_on_spelled_and_missing_addresses', () async {
    final Set<String> seenKinds = <String>{};

    await _sequences.runThenCheck(
      seed: 72601,
      runStep: (Random random, _Pair pair) =>
          _applyOnBothRecordingKind(random, pair, seenKinds),
      checkAfterSequence: _disposeNodeBacked,
    );
    expect(seenKinds, _everyKind);
  });
}
