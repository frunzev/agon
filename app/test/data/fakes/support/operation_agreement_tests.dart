import 'dart:math';

import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';

import 'twin_step_sequences.dart';

typedef NodeBackedTwin<FakeRepository, NodeBackedRepository> = ({
  FakeRepository fake,
  NodeBackedRepository nodeBacked,
});

typedef WorkspaceTwin<FakeRepository, NodeBackedRepository> = ({
  FakeRepository fake,
  NodeBackedRepository nodeBacked,
  FakeWorkspaceRepository workspaces,
  List<WorkspaceId> workspaceIds,
});

typedef FocusedTwinStep<Pair, Operation> = Future<void> Function(
  Random random,
  Pair pair,
  Operation focus,
);

typedef OperationMethodName<Operation> = String Function(Operation operation);

void _disposeNodeBacked<
  FakeRepository,
  NodeBackedRepository extends ChangeNotifier
>(Random random, NodeBackedTwin<FakeRepository, NodeBackedRepository> pair) {
  pair.nodeBacked.dispose();
}

void _disposeWorkspaceTwin<
  FakeRepository extends ChangeNotifier,
  NodeBackedRepository extends ChangeNotifier
>(Random random, WorkspaceTwin<FakeRepository, NodeBackedRepository> pair) {
  pair.nodeBacked.dispose();
  pair.fake.dispose();
}

void _testEachOperation<Pair, Operation extends Enum>({
  required List<Operation> operations,
  required String Function(Operation operation) nameTest,
  required int firstSeed,
  required TwinSequences<Pair> sequences,
  required FocusedTwinStep<Pair, Operation> runStep,
  required TwinPairCheck<Pair> checkAfterSequence,
}) {
  for (final Operation operation in operations) {
    test(nameTest(operation), () async {
      await sequences.runThenCheck(
        seed: firstSeed + operation.index,
        runStep: (Random random, Pair pair) =>
            runStep(random, pair, operation),
        checkAfterSequence: checkAfterSequence,
      );
    });
  }
}

void testEachOperationAgreesWithNodeBacked<
  FakeRepository,
  NodeBackedRepository extends ChangeNotifier,
  Operation extends Enum
>({
  required String typePrefix,
  required List<Operation> operations,
  required int firstSeed,
  required OperationMethodName<Operation> methodNameOf,
  required TwinSequences<NodeBackedTwin<FakeRepository, NodeBackedRepository>>
  sequences,
  required FocusedTwinStep<
    NodeBackedTwin<FakeRepository, NodeBackedRepository>,
    Operation
  >
  runStep,
}) {
  _testEachOperation<
    NodeBackedTwin<FakeRepository, NodeBackedRepository>,
    Operation
  >(
    operations: operations,
    nameTest: (Operation operation) =>
        '${typePrefix}_${methodNameOf(operation)}_property_agrees_with_the_'
        'node_backed_repository',
    firstSeed: firstSeed,
    sequences: sequences,
    runStep: runStep,
    checkAfterSequence:
        _disposeNodeBacked<FakeRepository, NodeBackedRepository>,
  );
}

void testEachFocusAgreesAcrossWorkspaces<
  FakeRepository extends ChangeNotifier,
  NodeBackedRepository extends ChangeNotifier,
  Focus extends Enum
>({
  required String typePrefix,
  required List<Focus> focuses,
  required int firstSeed,
  required OperationMethodName<Focus> methodNameOf,
  required TwinSequences<WorkspaceTwin<FakeRepository, NodeBackedRepository>>
  sequences,
  required FocusedTwinStep<
    WorkspaceTwin<FakeRepository, NodeBackedRepository>,
    Focus
  >
  runStep,
}) {
  _testEachOperation<
    WorkspaceTwin<FakeRepository, NodeBackedRepository>,
    Focus
  >(
    operations: focuses,
    nameTest: (Focus focus) =>
        '${typePrefix}_${methodNameOf(focus)}_property_agrees_with_the_node_'
        'across_workspaces',
    firstSeed: firstSeed,
    sequences: sequences,
    runStep: runStep,
    checkAfterSequence:
        _disposeWorkspaceTwin<FakeRepository, NodeBackedRepository>,
  );
}
