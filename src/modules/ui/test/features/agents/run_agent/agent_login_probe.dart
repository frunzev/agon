import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_section.dart';
import 'package:agent_orchestration/features/agents/connect_agent/login_terminal_panel.dart';
import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/container_logins.dart';
import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/planned_refusal.dart';
import '../../../support/screens/planned_refusal_agent_login_repository.dart';
import '../../../support/scripted_agent_login_repository.dart';
import '../../../support/widget_harness.dart';

final class RecordingAgentLoginRepository
    extends PlannedRefusalAgentLoginRepository
    with ChangeNotifier {
  RecordingAgentLoginRepository({required this.stored}) {
    stored.addListener(notifyListeners);
  }

  @override
  final ScriptedAgentLoginRepository stored;

  @override
  final PlannedRefusal refusal = PlannedRefusal();

  int statusChecks = 0;
  int terminalCloses = 0;
  bool isStatusHidden = false;

  void revealStatus() {
    isStatusHidden = false;
    notifyListeners();
  }

  @override
  AgentLoginStatus? findStatus() {
    if (isStatusHidden) {
      return null;
    }
    return stored.findStatus();
  }

  @override
  Future<void> checkStatus() {
    statusChecks += 1;
    return stored.checkStatus();
  }

  @override
  Future<void> closeTerminal() {
    terminalCloses += 1;
    return super.closeTerminal();
  }
}

AgentLoginStatus randomLoginStatus(Random random) {
  return buildLoginStatus(
    claude: pickOne(random, AgentLoginState.values),
    credential: random.nextBool()
        ? null
        : pickOne(random, AgentCredentialKind.values),
  );
}

RecordingAgentLoginRepository buildLoginRepository(AgentLoginStatus status) {
  return RecordingAgentLoginRepository(
    stored: ScriptedAgentLoginRepository(status: status),
  );
}

typedef LoginSectionCase = ({AgentPlace place, AgentLoginStatus status});

AgentLoginStatus randomStatusWithContainerCredential(Random random) {
  return buildLoginStatus(
    claude: pickOne(random, AgentLoginState.values),
    credential: pickOne(random, AgentCredentialKind.values),
  );
}

Future<RecordingAgentLoginRepository> pumpLoginSectionCase(
  WidgetTester tester,
  Random random,
  LoginSectionCase sectionCase,
) async {
  final RecordingAgentLoginRepository repository = buildLoginRepository(
    sectionCase.status,
  );
  await pumpLoginSections(
    tester,
    random,
    places: <AgentPlace>[sectionCase.place],
    repository: repository,
  );
  return repository;
}

LoginSectionCase randomLoginSectionCase(Random random) {
  return (
    place: pickOne(random, AgentPlace.values),
    status: randomLoginStatus(random),
  );
}

Future<LoginSectionCase> pumpRandomLoginSection(
  WidgetTester tester,
  Random random,
) async {
  final LoginSectionCase sectionCase = randomLoginSectionCase(random);
  await pumpLoginSectionCase(tester, random, sectionCase);
  return sectionCase;
}

Future<void> pumpLoginSections(
  WidgetTester tester,
  Random random, {
  required List<AgentPlace> places,
  required AgentLoginRepository repository,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(
    tester,
    width: randomWidth(random, least: narrowestWidth, most: widestWidth),
    child: Column(
      children: <Widget>[
        for (final AgentPlace place in places)
          AgentLoginSection(
            key: ValueKey<AgentPlace>(place),
            subscription: const AgentSubscription(AgentKind.claudeCode),
            place: place,
            repository: repository,
          ),
      ],
    ),
  );
}

Future<void> tapLoginButton(WidgetTester tester, String label) async {
  await tapVisible(tester, find.widgetWithText(AppButton, label).last);
  await pumpFrames(tester);
}

Finder findTerminalField() {
  return find.descendant(
    of: find.byType(LoginTerminalPanel),
    matching: find.byType(TextField),
  );
}

Future<void> enterTerminalText(WidgetTester tester, String text) async {
  await tester.ensureVisible(findTerminalField());
  await tester.enterText(findTerminalField(), text);
  await tester.pump(settleTime);
}

String describeClaudeAction(AgentLoginAction action) {
  return describeAgentLoginAction(action, AgentKind.claudeCode);
}
