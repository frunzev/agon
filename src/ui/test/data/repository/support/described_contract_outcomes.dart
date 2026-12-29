import 'named_step_outcomes.dart';

typedef DescribedContractOutcome = ({
  String name,
  Object? failure,
  String? returned,
});

Future<DescribedContractOutcome> runDescribedContractStep<Returned>({
  required String name,
  required Future<Returned> Function() step,
  required String? Function(Returned returned) describeReturned,
}) async {
  final Returned returned;
  try {
    returned = await step();
  } on Object catch (failure) {
    return (name: name, failure: failure, returned: null);
  }
  return (name: name, failure: null, returned: describeReturned(returned));
}

List<NamedStepOutcome> listNamedOutcomes(
  List<DescribedContractOutcome> outcomes,
) {
  return <NamedStepOutcome>[
    for (final DescribedContractOutcome outcome in outcomes)
      (name: outcome.name, failure: outcome.failure),
  ];
}
