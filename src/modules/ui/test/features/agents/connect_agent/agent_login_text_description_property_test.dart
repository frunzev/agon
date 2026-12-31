import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/presentation/support/plain_shown_text.dart';
import '../../../support/container_logins.dart';
import '../../../support/random_inputs.dart';

const String _apiKeyWords = 'API key';

const Map<AgentLoginState, String> _localStatusTexts =
    <AgentLoginState, String>{
      AgentLoginState.loggedIn: loggedInText,
      AgentLoginState.notLoggedIn: notLoggedInText,
      AgentLoginState.notInstalled: notInstalledText,
      AgentLoginState.unknown: unknownLoginText,
    };

AgentCredentialKind? _randomCredential(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return pickOne(random, AgentCredentialKind.values);
}

AgentLoginStatus _randomStatus(Random random) {
  return buildLoginStatus(
    claude: pickOne(random, AgentLoginState.values),
    credential: _randomCredential(random),
  );
}

AgentLoginDescription _describe(AgentPlace place, AgentLoginStatus status) {
  return describeAgentLogin(
    subscription: const AgentSubscription(AgentKind.claudeCode),
    place: place,
    status: status,
  );
}

void main() {
  test('test_describe_agent_login_property_equal_statuses_read_the_same', () {
    final Random random = seededRandom(91502);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentPlace place = pickOne(random, AgentPlace.values);
      final AgentLoginStatus status = _randomStatus(random);
      final AgentLoginStatus sameStatus = buildLoginStatus(
        claude: status.claudeLogin,
        credential: status.containerCredential,
      );

      final AgentLoginDescription first = _describe(place, status);
      final AgentLoginDescription second = _describe(place, sameStatus);

      expect(second.statusText, first.statusText);
      expect(second.detail, first.detail);
      expect(second.isReady, first.isReady);
    }
  });

  test('test_describe_local_login_property_only_the_claude_login_counts', () {
    final Random random = seededRandom(91503);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginStatus status = _randomStatus(random);
      final AgentLoginStatus statusWithoutCredential = buildLoginStatus(
        claude: status.claudeLogin,
        credential: null,
      );

      final AgentLoginDescription description = _describe(
        AgentPlace.localProcess,
        status,
      );
      final AgentLoginDescription withoutCredential = _describe(
        AgentPlace.localProcess,
        statusWithoutCredential,
      );

      expect(
        description.isReady,
        status.claudeLogin == AgentLoginState.loggedIn,
      );
      expect(description.statusText, withoutCredential.statusText);
      expect(description.detail, withoutCredential.detail);
    }
  });

  test('test_describe_local_login_property_each_login_reads_plainly', () {
    final Set<String> details = <String>{};

    for (final AgentLoginState login in AgentLoginState.values) {
      final AgentLoginStatus status = buildLoginStatus(
        claude: login,
        credential: null,
      );

      final AgentLoginDescription description = _describe(
        AgentPlace.localProcess,
        status,
      );

      expectPlainLabel(description.statusText);
      expectPlainSentences(description.detail);
      expect(description.statusText, _localStatusTexts[login]);
      details.add(description.detail);
    }

    expect(details.length, AgentLoginState.values.length);
  });

  test('test_describe_container_login_property_a_credential_decides_'
      'alone', () {
    final Random random = seededRandom(91504);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginStatus status = _randomStatus(random);
      final AgentCredentialKind? credential = status.containerCredential;
      final AgentLoginStatus otherLoginStatus = buildLoginStatus(
        claude: pickOne(random, AgentLoginState.values),
        credential: credential,
      );

      final AgentLoginDescription description = _describe(
        AgentPlace.container,
        status,
      );
      final AgentLoginDescription otherLogin = _describe(
        AgentPlace.container,
        otherLoginStatus,
      );

      expect(description.isReady, credential != null);
      expect(otherLogin.statusText, description.statusText);
      expect(otherLogin.detail, description.detail);
    }
  });

  test('test_describe_container_login_property_every_outcome_reads_'
      'plainly', () {
    final Set<String> details = <String>{};

    for (final AgentLoginState login in AgentLoginState.values) {
      for (final AgentCredentialKind? credential in <AgentCredentialKind?>[
        null,
        ...AgentCredentialKind.values,
      ]) {
        final AgentLoginStatus status = buildLoginStatus(
          claude: login,
          credential: credential,
        );

        final AgentLoginDescription description = _describe(
          AgentPlace.container,
          status,
        );

        expectPlainLabel(description.statusText);
        expectPlainSentences(description.detail);
        expect(
          description.statusText.contains(_apiKeyWords),
          credential == AgentCredentialKind.apiKey,
        );
        details.add(description.detail);
      }
    }

    expect(details.length, AgentCredentialKind.values.length + 1);
  });
}
