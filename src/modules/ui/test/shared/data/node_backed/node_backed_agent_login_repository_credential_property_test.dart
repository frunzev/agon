import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../fakes/support/agent_login_inputs.dart';
import '../fakes/support/agent_login_steps.dart';
import '../fakes/support/refusals.dart';
import 'support/node_backed_agent_login_rig.dart';

const String _prefix = 'test_node_backed_agent_login_repository';
const String _statusCommand = 'agent_login_status';
const int _sequenceIterations = 10;

void main() {
  test('${_prefix}_save_api_key_property_refuses_like_the_fake', () async {
    final Random random = seededRandom(75409);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginStatus status = randomKnownAgentLoginStatus(random);
      final AgentLoginRig rig = await buildCheckedAgentLoginRig(status);
      final FakeAgentLoginRepository fake = FakeAgentLoginRepository(
        status: status,
      );
      final String apiKey = random.nextBool()
          ? randomValidApiKey(random)
          : randomRefusedApiKey(random);

      final bool isNodeRefused = await isRefused(
        () => rig.repository.saveApiKey(apiKey),
        isRefusal: refusesWithStateError,
      );
      final bool isFakeRefused = await isRefused(
        () => fake.saveApiKey(apiKey),
        isRefusal: refusesWithStateError,
      );

      expect(isNodeRefused, isFakeRefused, reason: apiKey);
      expectSameLoginStatus(rig.repository.findStatus(), fake.findStatus());
    }
  });

  test('${_prefix}_save_api_key_property_keeps_the_claude_login', () async {
    final Random random = seededRandom(75410);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginStatus status = randomKnownAgentLoginStatus(random);
      final AgentLoginRig rig = await buildCheckedAgentLoginRig(status);

      await rig.repository.saveApiKey(randomValidApiKey(random));

      final AgentLoginStatus? saved = rig.repository.findStatus();
      expect(saved?.claudeLogin, status.claudeLogin);
      expect(saved?.containerCredential, AgentCredentialKind.apiKey);
    }
  });

  test('${_prefix}_save_api_key_property_saves_then_rechecks', () async {
    final Random random = seededRandom(75411);
    for (int i = 0; i < _sequenceIterations; i += 1) {
      final AgentLoginRig rig = buildAgentLoginRig(
        pollInterval: slowLoginPolling,
      );

      await rig.repository.saveApiKey(randomValidApiKey(random));

      expect(rig.node.receivedCommands, <String>[
        'save_agent_api_key',
        _statusCommand,
      ]);
      expect(rig.node.containerCredential, 'api_key');
      expect(rig.notifications.count, 1);
    }
  });

  test(
    '${_prefix}_remove_container_login_property_agrees_with_fake',
    () async {
      final Random random = seededRandom(75412);
      for (int i = 0; i < propertyIterations; i += 1) {
        final AgentLoginStatus status = randomKnownAgentLoginStatus(random);
        final AgentLoginRig rig = await buildCheckedAgentLoginRig(status);
        final FakeAgentLoginRepository fake = FakeAgentLoginRepository(
          status: status,
        );

        await removeFirstClaude(rig.repository);
        await removeFirstClaude(fake);

        expectSameLoginStatus(rig.repository.findStatus(), fake.findStatus());
        expect(rig.repository.findStatus()?.containerCredential, isNull);
      }
    },
  );

  test('${_prefix}_remove_container_login_property_is_idempotent', () async {
    final Random random = seededRandom(75413);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginStatus status = randomKnownAgentLoginStatus(random);
      final AgentLoginRig rig = await buildCheckedAgentLoginRig(status);

      await removeFirstClaude(rig.repository);
      final AgentLoginStatus? once = rig.repository.findStatus();
      await removeFirstClaude(rig.repository);

      expectSameLoginStatus(rig.repository.findStatus(), once);
      expect(once?.claudeLogin, status.claudeLogin);
    }
  });

  test(
    '${_prefix}_remove_container_login_property_removes_then_rechecks',
    () async {
      for (int i = 0; i < _sequenceIterations; i += 1) {
        final AgentLoginRig rig = buildAgentLoginRig(
          pollInterval: slowLoginPolling,
        );

        await removeFirstClaude(rig.repository);

        expect(rig.node.receivedCommands, <String>[
          'remove_agent_subscription',
          _statusCommand,
        ]);
        expect(rig.notifications.count, 1);
      }
    },
  );
}
