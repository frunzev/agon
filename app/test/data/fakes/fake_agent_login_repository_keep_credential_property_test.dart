import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/agent_login.dart';

import '../../support/random_inputs.dart';
import 'support/agent_login_inputs.dart';

void main() {
  test(
    'test_keep_container_credential_property_keeps_a_known_claude_login',
    () async {
      final Random random = seededRandom(63407);

      for (int i = 0; i < propertyIterations; i += 1) {
        final AgentLoginStatus status = randomKnownAgentLoginStatus(random);
        final FakeAgentLoginRepository repository = FakeAgentLoginRepository(
          status: status,
        );
        await repository.saveApiKey(randomValidApiKey(random));
        await repository.forgetCredential();

        expect(repository.findStatus()?.claudeLogin, status.claudeLogin);
      }
    },
  );

  test(
    'test_keep_container_credential_property_holds_the_newest_credential',
    () async {
      final Random random = seededRandom(63408);

      for (int i = 0; i < propertyIterations; i += 1) {
        final FakeAgentLoginRepository repository = FakeAgentLoginRepository(
          status: randomKnownAgentLoginStatus(random),
        );
        AgentCredentialKind? expected = repository
            .findStatus()
            ?.containerCredential;
        final int changes = random.nextInt(6);
        for (int change = 0; change < changes; change += 1) {
          if (random.nextBool()) {
            await repository.saveApiKey(randomValidApiKey(random));
            expected = AgentCredentialKind.apiKey;
          } else {
            await repository.forgetCredential();
            expected = null;
          }
        }

        expect(repository.findStatus()?.containerCredential, expected);
      }
    },
  );

  test(
    'test_keep_container_credential_property_notifies_once_per_change',
    () async {
      final Random random = seededRandom(63409);

      for (int i = 0; i < propertyIterations; i += 1) {
        final CountedRepository counted = buildCountedRepository(
          randomAgentLoginStatus(random),
        );
        final int notificationsBefore = counted.notifications.count;

        if (random.nextBool()) {
          await counted.repository.saveApiKey(randomValidApiKey(random));
        } else {
          await counted.repository.forgetCredential();
        }

        expect(counted.notifications.count, notificationsBefore + 1);
      }
    },
  );
}
