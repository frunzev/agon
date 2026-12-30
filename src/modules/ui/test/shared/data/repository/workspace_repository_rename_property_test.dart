import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/workspace_contract_checks.dart';
import 'support/workspace_contract_rigs.dart';
import 'support/workspace_contract_steps.dart';

const String _typePrefix = 'test_workspace_repository_rename_workspace';
const int _nameCount = 1000;
const List<String> _refusedNames = <String>[
  '',
  '   ',
  'Has Space',
  'UPPER',
  'under_score',
];

Future<List<WorkspaceOutcome>> _renameOnEveryRepository(
  KeyedWorkspaceWorld keyed,
  String name,
) {
  return runOnEveryWorkspaceRepository(
    keyed.world,
    (ContractWorkspaceImplementation implementation) =>
        implementation.repository.renameWorkspace(
          workspaceId: implementation.resolveKey(keyed.key),
          name: name,
        ),
  );
}

void main() {
  test(
    '${_typePrefix}_property_every_implementation_agrees_on_the_outcome',
    () async {
      await expectWorkspaceAgreementOn(86421, const <WorkspaceContractAction>[
        WorkspaceContractAction.renameWorkspace,
      ]);
    },
  );

  test('${_typePrefix}_property_only_the_name_changes', () async {
    final Random random = seededRandom(86422);
    for (int i = 0; i < workspaceContractIterations; i += 1) {
      final KeyedWorkspaceWorld keyed = await openRandomWorkspaceWorldWithKey(
        random,
      );
      final String name = 'renamed-${random.nextInt(_nameCount)}';
      final List<WorkspaceFields?> before = readFieldsOfEveryImplementation(
        keyed.world,
        keyed.key,
      );

      final List<WorkspaceOutcome> outcomes = await _renameOnEveryRepository(
        keyed,
        ' $name ',
      );

      final List<WorkspaceFields?> after = readFieldsOfEveryImplementation(
        keyed.world,
        keyed.key,
      );
      expectWorkspaceOutcomesAgree(outcomes);
      expect(isWorkspaceStepRefused(outcomes), isFalse);
      for (int index = 0; index < after.length; index += 1) {
        expect(after[index]?.name, name);
        expect(after[index]?.protectedFiles, before[index]?.protectedFiles);
        expect(after[index]?.approvalPolicy, before[index]?.approvalPolicy);
      }
    }
  });

  test('${_typePrefix}_property_a_refused_name_changes_nothing', () async {
    final Random random = seededRandom(86423);
    for (int i = 0; i < workspaceContractIterations; i += 1) {
      final KeyedWorkspaceWorld keyed = await openRandomWorkspaceWorldWithKey(
        random,
      );
      final List<String> before = describeContractWorkspaces(
        keyed.world.implementations.first,
      );

      final List<WorkspaceOutcome> outcomes = await _renameOnEveryRepository(
        keyed,
        pickOne(random, _refusedNames),
      );

      expectWorkspaceOutcomesAgree(outcomes);
      expect(isWorkspaceStepRefused(outcomes), isTrue);
      expectWorkspaceStateAgrees(keyed.world);
      expect(
        describeContractWorkspaces(keyed.world.implementations.first),
        before,
      );
    }
  });

  test('${_typePrefix}_property_missing_workspaces_change_nothing', () async {
    await expectMissingWorkspaceChangesNothing(
      86424,
      WorkspaceContractAction.renameWorkspace,
    );
  });
}
