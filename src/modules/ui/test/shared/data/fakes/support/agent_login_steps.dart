import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:flutter_test/flutter_test.dart';

void expectSameLoginStatus(
  AgentLoginStatus? actual,
  AgentLoginStatus? expected,
) {
  expect(actual?.claudeLogin, expected?.claudeLogin);
  expect(actual?.containerCredential, expected?.containerCredential);
}
