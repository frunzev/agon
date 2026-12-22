import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

import '../../bridge/support/node_json_primitives.dart';
import '../../support/random_inputs.dart';
import '../../support/random_step_sequences.dart';
import 'support/fake_and_node_device_pairs.dart';

const String _unknownDevicePrefix = 'unknown-';
const int _sequenceIterations = 40;
const int _longestSequence = 10;
const int _unknownTargetOdds = 6;
const String _succeededKind = 'succeeded';
const String _nodeRefusalKind = 'node';
const String _missingRecordKind = 'missing';
const String _deviceRefusalKind = 'device';
const Set<String> _everyKind = <String>{
  _succeededKind,
  _nodeRefusalKind,
  _missingRecordKind,
  _deviceRefusalKind,
};

enum _MembershipAction { revoke, join, leave }

typedef _MembershipStep = ({
  _MembershipAction action,
  DeviceId deviceId,
  WorkspaceId workspaceId,
});

DeviceId _pickTarget(Random random, List<Device> devices) {
  if (random.nextInt(_unknownTargetOdds) == 0) {
    return DeviceId('$_unknownDevicePrefix${randomUuidText(random)}');
  }
  return pickOne(random, devices).id;
}

WorkspaceId _pickWorkspace(Random random, List<Device> devices) {
  final List<WorkspaceId> joinedSomewhere = <WorkspaceId>[
    for (final Device device in devices) ...device.workspaces,
  ];
  if (joinedSomewhere.isEmpty || random.nextBool()) {
    return WorkspaceId(randomUuidText(random));
  }
  return pickOne(random, joinedSomewhere);
}

_MembershipStep _pickStep(
  Random random,
  List<Device> devices,
  _MembershipAction action,
) {
  return (
    action: action,
    deviceId: _pickTarget(random, devices),
    workspaceId: _pickWorkspace(random, devices),
  );
}

Future<Device> _applyStep(DeviceRepository repository, _MembershipStep step) {
  switch (step.action) {
    case _MembershipAction.revoke:
      return repository.revokeDevice(step.deviceId);
    case _MembershipAction.join:
      return repository.addDeviceToWorkspace(step.deviceId, step.workspaceId);
    case _MembershipAction.leave:
      return repository.removeDeviceFromWorkspace(
        step.deviceId,
        step.workspaceId,
      );
  }
}

String _describeSuccess(Device changed) => _succeededKind;

bool _isRefusal(Object problem) {
  return problem is StateError || problem is RecordNotFound;
}

String _describeRefusal(Object problem) {
  if (problem is AppServerRefusal) {
    return '$_nodeRefusalKind ${problem.status} ${problem.message}';
  }
  if (problem is RecordNotFound) {
    return '$_missingRecordKind ${problem.kind} ${problem.identifier}';
  }
  final StateError refusal = problem as StateError;
  return '$_deviceRefusalKind ${refusal.message}';
}

Future<String> _runStep(DeviceRepository repository, _MembershipStep step) {
  final Future<String> succeeded = _applyStep(
    repository,
    step,
  ).then(_describeSuccess);
  return succeeded.catchError(_describeRefusal, test: _isRefusal);
}

String _readKind(String outcome) => outcome.split(' ').first;

List<Object?> _describeDevices(List<Device> devices) {
  final List<Object?> descriptions = <Object?>[];
  for (final Device device in devices) {
    final List<String> workspaceValues = <String>[
      for (final WorkspaceId workspaceId in device.workspaces)
        workspaceId.value,
    ];
    descriptions.add(<Object?>[
      device.id.value,
      device.revoked,
      workspaceValues,
    ]);
  }
  return descriptions;
}

final class _AgreeingSteps {
  _AgreeingSteps(this.actions);

  final List<_MembershipAction> actions;
  final Set<String> seenKinds = <String>{};

  Future<void> takeStep(Random random, FakeAndNodeDevicePair pair) async {
    final _MembershipStep step = _pickStep(
      random,
      pair.fake.listDevices(),
      pickOne(random, actions),
    );
    final String fakeOutcome = await _runStep(pair.fake, step);
    final String nodeOutcome = await _runStep(pair.nodeBacked, step);

    expect(fakeOutcome, nodeOutcome, reason: '$step');
    expect(
      _describeDevices(pair.fake.listDevices()),
      _describeDevices(pair.nodeBacked.listDevices()),
    );
    seenKinds.add(_readKind(fakeOutcome));
  }
}

Future<Set<String>> _runAgreeingSequences(
  Random random,
  List<_MembershipAction> actions,
) async {
  final _AgreeingSteps steps = _AgreeingSteps(actions);
  await takeRandomStepsOnFreshSubjects(
    random,
    subjectCount: _sequenceIterations,
    longestSequence: _longestSequence,
    buildSubject: buildFakeAndNodeDevicePairWithoutPeerProblem,
    takeStep: steps.takeStep,
  );
  return steps.seenKinds;
}

void main() {
  test('test_revoke_device_property_refuses_the_same_steps_as_the_node_'
      'backed_repository', () async {
    final Set<String> seenKinds = await _runAgreeingSequences(
      seededRandom(71401),
      const <_MembershipAction>[_MembershipAction.revoke],
    );

    expect(seenKinds, <String>{
      _succeededKind,
      _nodeRefusalKind,
      _missingRecordKind,
    });
  });

  test('test_add_device_to_workspace_property_refuses_the_same_steps_as_the_'
      'node_backed_repository', () async {
    final Set<String> seenKinds = await _runAgreeingSequences(
      seededRandom(71402),
      const <_MembershipAction>[_MembershipAction.join],
    );

    expect(seenKinds, _everyKind);
  });

  test('test_remove_device_from_workspace_property_refuses_the_same_steps_as_'
      'the_node_backed_repository', () async {
    final Set<String> seenKinds = await _runAgreeingSequences(
      seededRandom(71403),
      const <_MembershipAction>[_MembershipAction.leave],
    );

    expect(seenKinds, <String>{
      _succeededKind,
      _nodeRefusalKind,
      _missingRecordKind,
    });
  });

  test('test_fake_device_repository_property_mixed_membership_sequences_end_'
      'like_the_node_backed_repository', () async {
    final Set<String> seenKinds = await _runAgreeingSequences(
      seededRandom(71404),
      _MembershipAction.values,
    );

    expect(seenKinds, _everyKind);
  });
}
