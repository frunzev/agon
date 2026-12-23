import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../support/random_account_json.dart';
import '../support/wire_json_edits.dart';
import 'support/rebuilt_status_views.dart';
import 'support/status_problem_properties.dart';

const StatusProblemField _hostingProblem = StatusProblemField(
  wireField: 'hosting_problem',
  sampleProblems: <String>[
    'the app server cannot listen on port 8731: address in use',
    'the hosted app server record is damaged',
  ],
  nestedProblem: 'the app server cannot listen',
  readProblem: _readHostingProblem,
  replaceProblem: _withHostingProblem,
);

String? _readHostingProblem(StatusView status) => status.hostingProblem;

StatusView _withHostingProblem(StatusView status, String? problem) {
  return rebuildStatusView(
    status,
    hostingProblem: problem,
    rendezvousProblem: status.rendezvousProblem,
  );
}

void main() {
  testStatusKeepsProblem(_hostingProblem, seed: 94101);
  testMissingStatusProblemMeansNone(_hostingProblem, seed: 94102);
  testNonTextStatusProblemIsRejected(_hostingProblem, seed: 94103);
  testStatusProblemRoundTrips(_hostingProblem, seed: 94105);
  testStatusProblemChangesNothingElse(_hostingProblem, seed: 94107);

  test('test_status_view_from_json_property_'
      'hosting_problem_leaves_the_rendezvous_problem_alone', () {
    final Random random = seededRandom(94104);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject statusJson = _hostingProblem.randomStatusJson(
        random,
        problem: _hostingProblem.randomProblem(random),
      );
      final JsonObject clearedJson = replaceWireField(
        statusJson,
        _hostingProblem.wireField,
        null,
      );

      final StatusView status = StatusView.fromJson(statusJson);
      final StatusView cleared = StatusView.fromJson(clearedJson);

      expect(status.rendezvousProblem, cleared.rendezvousProblem);
      expect(status.serverReachable, cleared.serverReachable);
      expect(status.account?.device.id, cleared.account?.device.id);
    }
  });

  test('test_status_view_to_json_property_always_writes_hosting_problem', () {
    final Random random = seededRandom(94106);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StatusView status = StatusView.fromJson(
        removeWireField(
          randomStatusViewJson(random),
          _hostingProblem.wireField,
        ),
      );

      final JsonObject encoded = decodeObject(status.toJson());

      expect(encoded.containsKey(_hostingProblem.wireField), isTrue);
      expect(encoded[_hostingProblem.wireField], isNull);
    }
  });

  test('test_status_view_constructor_property_keeps_no_hosting_problem', () {
    final Random random = seededRandom(94108);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StatusView original = StatusView.fromJson(
        _hostingProblem.randomStatusJson(
          random,
          problem: _hostingProblem.randomProblem(random),
        ),
      );

      final StatusView cleared = _withHostingProblem(original, null);

      expect(cleared.hostingProblem, isNull);
      expect(cleared.rendezvousProblem, original.rendezvousProblem);
    }
  });
}
