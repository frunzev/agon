import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

typedef ContractStep = Future<void> Function();

typedef StepOutcome<Result> = ({Result? value, Object? failure});

Future<Object?> findStepFailure(ContractStep step) async {
  try {
    await step();
  } on Object catch (error) {
    return error;
  }
  return null;
}

bool isContractRefusal(Object? failure) {
  return failure is StateError || failure is ArgumentError;
}

void expectRecordNotFound(
  Object? failure, {
  required String identifier,
  required String reason,
}) {
  expect(failure, isA<RecordNotFound>(), reason: reason);
  final RecordNotFound notFound = failure! as RecordNotFound;
  expect(notFound.identifier, identifier, reason: reason);
}

Future<StepOutcome<Result>> runContractStep<Result>(
  Future<Result> Function() step,
) async {
  try {
    final Result value = await step();
    return (value: value, failure: null);
  } on Object catch (error) {
    return (value: null, failure: error);
  }
}
