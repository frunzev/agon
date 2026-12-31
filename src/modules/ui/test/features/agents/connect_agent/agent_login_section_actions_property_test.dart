import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/features/agents/connect_agent/login_terminal_panel.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_button_style.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/container_logins.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/planned_refusal.dart';
import '../run_agent/agent_login_probe.dart';

final AgentLoginStatus _notLoggedIn = buildLoginStatus(
  claude: AgentLoginState.notLoggedIn,
  credential: null,
);

List<AgentLoginAction> _listClaudeActions(LoginSectionCase sectionCase) {
  return chooseAgentLoginActions(
    subscription: const AgentSubscription(AgentKind.claudeCode),
    place: sectionCase.place,
    status: sectionCase.status,
  );
}

LoginSectionCase _randomCaseWithActions(Random random) {
  while (true) {
    final LoginSectionCase sectionCase = randomLoginSectionCase(random);
    if (_listClaudeActions(sectionCase).isNotEmpty) {
      return sectionCase;
    }
  }
}

typedef _PumpedAction = ({
  LoginSectionCase actionCase,
  RecordingAgentLoginRepository repository,
  AgentLoginAction action,
});

Future<_PumpedAction> _pumpRandomAction(
  WidgetTester tester,
  Random random,
) async {
  final LoginSectionCase actionCase = _randomCaseWithActions(random);
  final RecordingAgentLoginRepository repository = await pumpLoginSectionCase(
    tester,
    random,
    actionCase,
  );
  final AgentLoginAction action = pickOne(
    random,
    _listClaudeActions(actionCase),
  );
  return (actionCase: actionCase, repository: repository, action: action);
}

List<Object?> _describeLoginState(RecordingAgentLoginRepository repository) {
  final AgentLoginStatus? status = repository.findStatus();
  final LoginTerminal? terminal = repository.findTerminal();
  return <Object?>[
    status?.claudeLogin,
    status?.containerCredential,
    terminal?.place,
    terminal?.state,
    terminal?.lines.length,
  ];
}

void main() {
  testWidgets('test_agent_login_section_build_action_button_property_'
      'terminals_open_where_the_button_says', (WidgetTester tester) async {
    final Random random = seededRandom(108701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _PumpedAction pumped = await _pumpRandomAction(tester, random);
      final bool opensTerminal =
          pumped.action == AgentLoginAction.logIn ||
          pumped.action == AgentLoginAction.connect;

      await tapLoginButton(tester, describeClaudeAction(pumped.action));

      final LoginTerminal? terminal = pumped.repository.findTerminal();
      expect(terminal?.place, opensTerminal ? pumped.actionCase.place : null);
      final Matcher panelShown = opensTerminal ? findsOneWidget : findsNothing;
      expect(find.byType(LoginTerminalPanel), panelShown);
    }
  });

  testWidgets('test_agent_login_section_build_action_button_property_'
      'starting_actions_are_primary', (WidgetTester tester) async {
    final Random random = seededRandom(108702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final LoginSectionCase actionCase = _randomCaseWithActions(random);
      await pumpLoginSectionCase(tester, random, actionCase);

      for (final AgentLoginAction action in _listClaudeActions(actionCase)) {
        final AppButton button = tester.widget<AppButton>(
          find.widgetWithText(AppButton, describeClaudeAction(action)),
        );
        final bool starts =
            action == AgentLoginAction.logIn ||
            action == AgentLoginAction.connect;
        expect(
          button.tone,
          starts ? ButtonTone.primary : ButtonTone.secondary,
        );
        expect(button.onPressed, isNotNull);
      }
    }
  });

  testWidgets('test_agent_login_section_build_action_button_property_'
      'disconnect_forgets_only_the_credential', (WidgetTester tester) async {
    final Random random = seededRandom(108703);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AgentLoginStatus status = randomStatusWithContainerCredential(
        random,
      );
      final RecordingAgentLoginRepository repository =
          await pumpLoginSectionCase(tester, random, (
            place: AgentPlace.container,
            status: status,
          ));

      await tapLoginButton(tester, disconnectLabel);

      expect(repository.findStatus()?.containerCredential, isNull);
      expect(repository.findStatus()?.claudeLogin, status.claudeLogin);
      expect(repository.findTerminal(), isNull);
    }
  });

  testWidgets('test_agent_login_section_run_login_action_property_a_'
      'refusal_names_the_section', (WidgetTester tester) async {
    final Random random = seededRandom(108704);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _PumpedAction pumped = await _pumpRandomAction(tester, random);
      if (pumped.action == AgentLoginAction.useApiKey) {
        continue;
      }
      final ExplainedRefusal planned = randomExplainedRefusal(random);
      pumped.repository.refusal.problem = planned.problem;
      final String label = describeClaudeAction(pumped.action);

      await tapLoginButton(tester, label);

      final String title = describeAgentLoginTitle(
        subscription: const AgentSubscription(AgentKind.claudeCode),
        place: pumped.actionCase.place,
      );
      expect(find.text(title), findsWidgets);
      expect(find.text('$label did not work'), findsOneWidget);
      expect(find.text(planned.explanation), findsOneWidget);
    }
  });

  testWidgets('test_agent_login_section_run_login_action_property_a_'
      'refusal_changes_nothing', (WidgetTester tester) async {
    final Random random = seededRandom(108705);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _PumpedAction pumped = await _pumpRandomAction(tester, random);
      final List<Object?> stateBefore = _describeLoginState(pumped.repository);
      pumped.repository.refusal.problem = randomExplainedRefusal(random)
          .problem;

      await tapLoginButton(tester, describeClaudeAction(pumped.action));
      pumped.repository.refusal.problem = null;

      expect(_describeLoginState(pumped.repository), stateBefore);
    }
  });

  testWidgets('test_agent_login_section_run_login_action_property_typing_'
      'into_an_ended_login_is_refused', (WidgetTester tester) async {
    final Random random = seededRandom(108706);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RecordingAgentLoginRepository repository =
          await pumpLoginSectionCase(tester, random, (
            place: AgentPlace.localProcess,
            status: _notLoggedIn,
          ));
      await tapLoginButton(tester, logInLabel);
      final String code = 'code-${random.nextInt(100000)}';
      await enterTerminalText(tester, code);
      final Finder send = find.widgetWithText(AppButton, sendLabel);
      await tester.ensureVisible(send);
      await tester.pump();
      if (random.nextBool()) {
        await repository.stored.failLogin('stopped $i');
      } else {
        await repository.stored.finishLogin();
      }

      await tester.tap(send, warnIfMissed: false);
      await pumpFrames(tester);

      final LoginTerminal? terminal = repository.findTerminal();
      expect(find.text('$sendLabel did not work'), findsOneWidget);
      expect(terminal?.lines ?? const <String>[], isNot(contains(code)));
    }
  });
}
