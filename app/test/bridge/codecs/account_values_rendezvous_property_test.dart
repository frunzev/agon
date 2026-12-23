import 'package:agent_orchestration/bridge/codecs/account_values.dart';

import 'support/rebuilt_status_views.dart';
import 'support/status_problem_properties.dart';

const StatusProblemField _rendezvousProblem = StatusProblemField(
  wireField: 'rendezvous_problem',
  sampleProblems: <String>[
    'no peer endpoint',
    'the relay did not answer in 10 seconds',
  ],
  nestedProblem: 'no peer endpoint',
  readProblem: _readRendezvousProblem,
  replaceProblem: _withRendezvousProblem,
);

String? _readRendezvousProblem(StatusView status) => status.rendezvousProblem;

StatusView _withRendezvousProblem(StatusView status, String? problem) {
  return rebuildStatusView(
    status,
    hostingProblem: status.hostingProblem,
    rendezvousProblem: problem,
  );
}

void main() {
  testStatusKeepsProblem(_rendezvousProblem, seed: 73201);
  testMissingStatusProblemMeansNone(_rendezvousProblem, seed: 73202);
  testNonTextStatusProblemIsRejected(_rendezvousProblem, seed: 73203);
  testStatusProblemRoundTrips(_rendezvousProblem, seed: 73204);
  testStatusProblemChangesNothingElse(_rendezvousProblem, seed: 73205);
}
