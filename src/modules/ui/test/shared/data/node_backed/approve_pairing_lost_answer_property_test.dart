import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fixed_clock.dart';
import '../../../support/random_inputs.dart';
import '../../desktop/support/time_passing.dart';
import 'support/join_words_node.dart';
import 'support/lost_answers.dart';
import 'support/pairing_repository_harness.dart';
import 'support/simulated_node_replies.dart';
import 'support/simulated_pairing_node.dart';

const int _iterations = 10;
const int _mostWorkspaces = 3;
const Set<String> _deviceReads = <String>{'list_devices'};

Future<void> _waitForRequest(NodeBackedPairingRepository repository) async {
  await repository.startPairing();
  await waitUntil(() => repository.findPendingRequest() != null);
}

void main() {
  testWidgets('test_approve_pairing_property_an_approval_outlives_lost_'
      'answers', (WidgetTester tester) async {
    final Random random = seededRandom(90721);
    for (int i = 0; i < _iterations; i += 1) {
      final SimulatedPairingNode simulated = buildPairingNode();
      final LostAnswers lostAnswers = LostAnswers(
        random: random,
        answer: simulated.answer,
        serverCommands: _deviceReads,
        isNextLost: random.nextBool,
      );
      final NodeBackedPairingRepository repository =
          NodeBackedPairingRepository(
            channel: buildSimulatedChannel(lostAnswers.deliver),
            clock: FixedClock(pairingStart),
            pollInterval: joinWordsPollInterval,
          );
      final int workspaceCount = 1 + random.nextInt(_mostWorkspaces);
      final List<WorkspaceId> workspaces = <WorkspaceId>[
        for (int j = 0; j < workspaceCount; j += 1) WorkspaceId('w-$j'),
      ];
      await pumpUntilOver(tester, _waitForRequest(repository));

      final Future<Device> approving = repository.approvePairing(workspaces);
      await pumpUntilOver(tester, approving);

      final Device approved = await approving;
      expect(approved.sealingPublicKey, simulatedJoiningKey);
      expect(simulated.approvedWorkspaceIds, workspaces);
      expect(repository.findActiveSession(), isNull);
      repository.dispose();
    }
  });
}
