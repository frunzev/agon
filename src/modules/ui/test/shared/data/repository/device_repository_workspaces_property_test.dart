import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_step_sequences.dart';
import 'support/contract_step_failures.dart';
import 'support/device_contract_rigs.dart';
import 'support/device_membership_checks.dart';
import 'support/random_membership_worlds.dart';

const String _typePrefix = 'test_device_repository';
const int _worldIterations = 10;
const int _longestSequence = 8;

Future<void> _addThenChangeRandomly(
  Random random,
  DeviceContractWorld world,
) async {
  await expectMembershipChangeAgrees(random, world, MembershipChange.add);
  await expectMembershipChangeAgrees(
    random,
    world,
    pickOne(random, MembershipChange.values),
  );
}

Future<void> _removeRandomly(Random random, DeviceContractWorld world) {
  return expectMembershipChangeAgrees(random, world, MembershipChange.remove);
}

void main() {
  test('${_typePrefix}_add_device_to_workspace_property_every_'
      'implementation_agrees_on_random_additions', () async {
    await takeRandomStepsOnFreshSubjects(
      seededRandom(84804),
      subjectCount: _worldIterations,
      longestSequence: _longestSequence,
      buildSubject: buildMembershipWorld,
      takeStep: _addThenChangeRandomly,
    );
  });

  test('${_typePrefix}_add_device_to_workspace_property_adds_the_'
      'workspace_exactly_once', () async {
    final Random random = seededRandom(84805);
    for (int i = 0; i < _worldIterations; i += 1) {
      final (
        :DeviceContractWorld world,
        :DeviceId deviceId,
        :WorkspaceId workspaceId,
      ) = await pickMembershipInRandomWorld(
        random,
      );

      for (int attempt = 0; attempt < 2; attempt += 1) {
        await changeMembershipOnEvery(
          world.implementations,
          change: MembershipChange.add,
          deviceId: deviceId,
          workspaceId: workspaceId,
        );
      }

      for (final NamedDeviceRepository implementation
          in world.implementations) {
        for (final Device device in implementation.repository.listDevices()) {
          final List<WorkspaceId> joined = device.workspaces
              .where((WorkspaceId candidate) => candidate == workspaceId)
              .toList();
          expect(joined.length, lessThanOrEqualTo(1));
        }
      }
    }
  });

  test('${_typePrefix}_add_device_to_workspace_property_add_then_remove_'
      'restores_the_workspaces', () async {
    final Random random = seededRandom(84806);
    for (int i = 0; i < _worldIterations; i += 1) {
      final (
        :DeviceContractWorld world,
        :DeviceRepository first,
        :Device target,
      ) = await pickOtherDeviceInRandomWorld(
        random,
      );
      final WorkspaceId workspaceId = pickWorkspaceId(random, first);

      for (final NamedDeviceRepository implementation
          in world.implementations) {
        final DeviceRepository repository = implementation.repository;
        final DeviceProjection before = projectDevice(
          repository.findDevice(target.id),
        );
        final StepOutcome<Device> adding = await runContractStep(
          () => repository.addDeviceToWorkspace(target.id, workspaceId),
        );
        if (adding.value == null) {
          expect(isContractRefusal(adding.failure), isTrue);
          continue;
        }

        await repository.removeDeviceFromWorkspace(target.id, workspaceId);

        expect(
          projectDevice(repository.findDevice(target.id)),
          before,
          reason: implementation.name,
        );
      }
    }
  });

  test('${_typePrefix}_remove_device_from_workspace_property_every_'
      'implementation_agrees_on_random_removals', () async {
    await takeRandomStepsOnFreshSubjects(
      seededRandom(84807),
      subjectCount: _worldIterations,
      longestSequence: _longestSequence,
      buildSubject: buildMembershipWorld,
      takeStep: _removeRandomly,
    );
  });

  test('${_typePrefix}_remove_device_from_workspace_property_removes_'
      'every_trace_of_the_workspace', () async {
    final Random random = seededRandom(84808);
    for (int i = 0; i < _worldIterations; i += 1) {
      final (
        :DeviceContractWorld world,
        :DeviceId deviceId,
        :WorkspaceId workspaceId,
      ) = await pickMembershipInRandomWorld(
        random,
      );

      final List<MembershipOutcome> outcomes = await changeMembershipOnEvery(
        world.implementations,
        change: MembershipChange.remove,
        deviceId: deviceId,
        workspaceId: workspaceId,
      );

      for (final (:String name, :Device changed, :DeviceRepository repository)
          in listChangedDevices(outcomes, world)) {
        expect(changed.workspaces, isNot(contains(workspaceId)));
        expect(
          repository.findDevice(deviceId).workspaces,
          isNot(contains(workspaceId)),
          reason: name,
        );
      }
    }
  });

  test('${_typePrefix}_remove_device_from_workspace_property_a_non_member_'
      'is_refused_as_not_found', () async {
    final Random random = seededRandom(84809);
    for (int i = 0; i < _worldIterations; i += 1) {
      final DeviceContractWorld world = await buildMembershipWorld(random);
      final DeviceRepository first = world.implementations.first.repository;
      final Device target = pickOne(random, first.listDevices());
      final WorkspaceId absent = WorkspaceId(
        'never-joined-${random.nextInt(1 << 30)}',
      );

      final List<MembershipOutcome> outcomes = await changeMembershipOnEvery(
        world.implementations,
        change: MembershipChange.remove,
        deviceId: target.id,
        workspaceId: absent,
      );

      for (final MembershipOutcome outcome in outcomes) {
        expect(
          classifyMembershipOutcome(outcome),
          'app server $notFoundStatus',
          reason: outcome.name,
        );
      }
    }
  });
}
