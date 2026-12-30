import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import 'contract_step_failures.dart';

typedef NamedStepOutcome = ({String name, Object? failure});

typedef NamedRepository<Repository> = ({String name, Repository repository});

typedef RepositoryStep<Repository> = Future<Object?> Function(
  Repository repository,
);

typedef RunOnNamedRepositories<Repository> =
    Future<List<NamedStepOutcome>> Function(
      List<NamedRepository<Repository>> implementations,
      RepositoryStep<Repository> step,
    );

typedef ExpectSameNamedOutcome = void Function(
  List<NamedStepOutcome> outcomes, {
  required String label,
});

Future<List<NamedStepOutcome>> runOnNamedRepositories<Repository>(
  List<NamedRepository<Repository>> implementations,
  RepositoryStep<Repository> step,
) async {
  final List<NamedStepOutcome> outcomes = <NamedStepOutcome>[];
  for (final NamedRepository<Repository> implementation in implementations) {
    final Object? failure = await findStepFailure(
      () => step(implementation.repository),
    );
    outcomes.add((name: implementation.name, failure: failure));
  }
  return outcomes;
}

void expectSameNamedOutcome(
  List<NamedStepOutcome> outcomes, {
  required String label,
}) {
  final bool isFirstRefused = outcomes.first.failure != null;
  for (final NamedStepOutcome outcome in outcomes) {
    expect(outcome.failure != null, isFirstRefused, reason: '$label $outcome');
    if (outcome.failure != null) {
      final bool isExpected =
          isContractRefusal(outcome.failure) ||
          outcome.failure is RecordNotFound;
      expect(isExpected, isTrue, reason: '$label $outcome');
    }
  }
}
