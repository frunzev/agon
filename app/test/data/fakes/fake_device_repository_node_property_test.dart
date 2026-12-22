import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';

import '../../support/random_inputs.dart';
import '../../support/random_step_sequences.dart';
import '../repository/support/device_contract_rigs.dart';
import 'support/fake_and_node_device_pairs.dart';

const int _sequenceIterations = 40;
const int _longestSequence = 10;

typedef _Change = Future<Device> Function(DeviceRepository repository);

_Change? _pickValidChange(Random random, FakeDeviceRepository fake) {
  final Device device = pickOne(random, fake.listDevices());
  final bool canRevoke =
      device.id.value != pairedThisDeviceText && !device.revoked;
  final bool canLeave = device.workspaces.isNotEmpty;

  if (canRevoke && random.nextBool()) {
    return (DeviceRepository repository) => repository.revokeDevice(device.id);
  }
  if (canLeave && random.nextBool()) {
    final WorkspaceId left = pickOne(random, device.workspaces);
    return (DeviceRepository repository) =>
        repository.removeDeviceFromWorkspace(device.id, left);
  }
  final List<WorkspaceId> joinable = <WorkspaceId>[
    for (final WorkspaceId held in fake.currentDevice().workspaces)
      if (!device.revoked && !device.workspaces.contains(held)) held,
  ];
  if (joinable.isEmpty) {
    return null;
  }
  final WorkspaceId joined = pickOne(random, joinable);
  return (DeviceRepository repository) =>
      repository.addDeviceToWorkspace(device.id, joined);
}

Future<FakeAndNodeDevicePair> _buildChangedPair(
  Random random, {
  required String? peerProblem,
}) async {
  final FakeAndNodeDevicePair pair = await buildFakeAndNodeDevicePair(
    random,
    peerProblem: peerProblem,
  );
  final int stepCount = random.nextInt(_longestSequence);
  for (int step = 0; step < stepCount; step += 1) {
    await _changeBoth(random, pair);
  }
  return pair;
}

Future<void> _changeBoth(Random random, FakeAndNodeDevicePair pair) async {
  final _Change? change = _pickValidChange(random, pair.fake);
  if (change == null) {
    return;
  }

  final Device fromFake = await change(pair.fake);
  final Device fromNode = await change(pair.nodeBacked);

  expect(projectDevice(fromFake), projectDevice(fromNode));
}

Future<void> _changeBothAndCompareLists(
  Random random,
  FakeAndNodeDevicePair pair,
) async {
  await _changeBoth(random, pair);

  expect(
    projectDevices(pair.fake.listDevices()),
    orderedEquals(projectDevices(pair.nodeBacked.listDevices())),
  );
}

void main() {
  test(
    'test_fake_device_repository_property_changes_agree_with_the_node_backed_'
    'repository',
    () async {
      await takeRandomStepsOnFreshSubjects(
        seededRandom(64401),
        subjectCount: _sequenceIterations,
        longestSequence: _longestSequence,
        buildSubject: buildFakeAndNodeDevicePairWithoutPeerProblem,
        takeStep: _changeBothAndCompareLists,
      );
    },
  );

  test(
    'test_current_device_property_agrees_with_the_node_backed_repository',
    () async {
      final Random random = seededRandom(64402);

      for (int i = 0; i < _sequenceIterations; i += 1) {
        final FakeAndNodeDevicePair pair = await _buildChangedPair(
          random,
          peerProblem: null,
        );

        expect(
          projectDevice(pair.fake.currentDevice()),
          projectDevice(pair.nodeBacked.currentDevice()),
        );
      }
    },
  );

  test('test_find_peer_address_problem_property_agrees_with_the_node_backed_'
      'repository', () async {
    final Random random = seededRandom(64403);

    for (int i = 0; i < _sequenceIterations; i += 1) {
      final String? problem = random.nextBool()
          ? null
          : 'no relay ${randomText(random)}';
      final FakeAndNodeDevicePair pair = await _buildChangedPair(
        random,
        peerProblem: problem,
      );

      expect(
        pair.fake.findPeerAddressProblem(),
        pair.nodeBacked.findPeerAddressProblem(),
      );
    }
  });

  test(
    'test_find_device_property_agrees_with_the_node_backed_repository',
    () async {
      final Random random = seededRandom(64404);

      for (int i = 0; i < _sequenceIterations; i += 1) {
        final FakeAndNodeDevicePair pair = await _buildChangedPair(
          random,
          peerProblem: null,
        );

        for (final Device listed in pair.nodeBacked.listDevices()) {
          expect(
            projectDevice(pair.fake.findDevice(listed.id)),
            projectDevice(pair.nodeBacked.findDevice(listed.id)),
          );
        }
      }
    },
  );
}
