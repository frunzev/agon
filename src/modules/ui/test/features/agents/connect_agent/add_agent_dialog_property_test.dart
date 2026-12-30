import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/add_agent_dialog.dart';
import 'package:agent_orchestration/features/agents/connect_agent/agent_login_terminal.dart';
import 'package:agent_orchestration/features/agents/connect_agent/login_computers.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/parts/support/deletion_review_harness.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/form_finders.dart';
import '../../../support/fresh_app_pumps.dart';
import '../../../support/random_inputs.dart';

const int _mostComputers = 4;

LoginComputer _buildComputer(int number, {required AgentPlace? loginPlace}) {
  return LoginComputer(
    deviceId: DeviceId('computer-$number'),
    name: 'Computer $number',
    standing: 'Standing $number',
    loginPlace: loginPlace,
    elsewhereHint: loginPlace == null ? 'Hint $number' : null,
  );
}

LoginComputer _randomComputer(Random random, int number) {
  return _buildComputer(
    number,
    loginPlace: random.nextBool() ? AgentPlace.localProcess : null,
  );
}

Future<FakeAgentLoginRepository> _pumpDialog(
  WidgetTester tester,
  Random random, {
  required AgentKind agent,
  required List<LoginComputer> computers,
}) async {
  final FakeAgentLoginRepository repository = FakeAgentLoginRepository(
    status: null,
  );
  await pumpInFreshAppAtRandomWidth(
    tester,
    random: random,
    child: AddAgentDialog(
      subscription: AgentSubscription(agent),
      computers: computers,
      repository: repository,
    ),
  );
  return repository;
}

bool _canLogIn(WidgetTester tester) {
  final AppButton logInButton = tester.widget(
    find.widgetWithText(AppButton, logInAndAddLabel),
  );
  return logInButton.onPressed != null;
}

void main() {
  testWidgets('test_build_property_only_a_login_place_lets_people_log_in', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(98801);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int computerCount = 1 + random.nextInt(_mostComputers);
      final List<LoginComputer> computers = <LoginComputer>[
        for (int number = 0; number < computerCount; number += 1)
          _randomComputer(random, number),
      ];
      await _pumpDialog(
        tester,
        random,
        agent: pickOne(random, AgentKind.values),
        computers: computers,
      );

      for (final LoginComputer computer in computers) {
        await tapVisible(tester, find.text(computer.name));
        await tester.pump();

        final String? hint = computer.elsewhereHint;
        expect(_canLogIn(tester), computer.loginPlace != null);
        expect(
          find.textContaining('Hint'),
          hint == null ? findsNothing : findsOneWidget,
        );
        if (hint != null) {
          expect(find.text(hint), findsOneWidget);
        }
      }
    }
  });

  testWidgets('test_follow_login_property_no_place_shows_no_terminal', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(98802);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AgentKind agent = pickOne(random, AgentKind.values);
      final bool hasComputer = random.nextBool();
      final FakeAgentLoginRepository repository = await _pumpDialog(
        tester,
        random,
        agent: agent,
        computers: <LoginComputer>[
          if (hasComputer) _buildComputer(i, loginPlace: null),
        ],
      );
      expect(_canLogIn(tester), isFalse);
      expect(
        find.text(noLoginComputerText),
        hasComputer ? findsNothing : findsOneWidget,
      );

      await repository.openTerminal(agent, AgentPlace.localProcess);
      await tester.pump();
      expect(find.byType(AgentLoginTerminal), findsNothing);

      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pump();
      expect(repository.findTerminal(), isNotNull);
    }
  });

  testWidgets('test_dispose_property_an_open_login_is_closed', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(98803);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeAgentLoginRepository repository = await _pumpDialog(
        tester,
        random,
        agent: pickOne(random, AgentKind.values),
        computers: <LoginComputer>[
          _buildComputer(i, loginPlace: AgentPlace.localProcess),
        ],
      );
      await tapAppButton(tester, logInAndAddLabel);
      expect(find.byType(AgentLoginTerminal), findsOneWidget);

      await tester.pumpWidget(const SizedBox.shrink());
      await pumpFrames(tester);

      expect(repository.findTerminal(), isNull);
    }
  });
}
