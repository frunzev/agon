import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';
import '../../../support/runner_pages.dart';
import '../../../support/sample_runners.dart';
import '../../../support/scripted_agent_login_repository.dart';

Future<ScriptedAgentLoginRepository> _openThisComputer(
  WidgetTester tester,
  Random random,
) async {
  final ScriptedAgentLoginRepository logins = ScriptedAgentLoginRepository(
    status: randomStatusWithExtraLogins(random),
  );
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: const RunnerDetailRoute(thisRunnerDeviceId),
    dependencies: replaceRepositories(
      buildGalleryDependencies(),
      deviceRepository: buildRunnerDevices(peerAddressProblem: null),
      agentLoginRepository: logins,
      runnerRepository: buildOfferingRunners(
        runners: <Runner>[buildOnlineRunnerOn(thisRunnerDeviceId)],
        offers: const <PlaceOffer>[
          PlaceOffer(place: AgentPlace.container, problem: null),
          PlaceOffer(place: AgentPlace.localProcess, problem: null),
        ],
        problem: null,
      ),
    ),
  );
  return logins;
}

Finder _findLoginSection(AgentSubscription subscription) {
  final String title = describeAgentLoginTitle(
    subscription: subscription,
    place: AgentPlace.localProcess,
  );
  return find.byWidgetPredicate(
    (Widget widget) => widget is PageSection && widget.title == title,
  );
}

void main() {
  testWidgets('test_runner_detail_property_every_subscription_has_its_'
      'own_login', (WidgetTester tester) async {
    final Random random = seededRandom(1812301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedAgentLoginRepository logins = await _openThisComputer(
        tester,
        random,
      );
      final AgentLoginStatus status = logins.findStatus()!;

      for (final RunnerAgent extra in status.extraLogins) {
        final Finder section = _findLoginSection(extra.subscription);
        final AgentLoginDescription expected = describeAgentLogin(
          subscription: extra.subscription,
          place: AgentPlace.localProcess,
          status: status,
        );
        if (!offeredAgents.contains(extra.agent)) {
          expect(section, findsNothing);
          continue;
        }
        expect(section, findsOneWidget);
        expect(
          find.descendant(
            of: section,
            matching: find.text(expected.statusText),
          ),
          findsOneWidget,
        );
      }
    }
  });

  testWidgets('test_runner_detail_property_a_login_is_for_the_tapped_'
      'subscription', (WidgetTester tester) async {
    final Random random = seededRandom(1812302);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedAgentLoginRepository logins = await _openThisComputer(
        tester,
        random,
      );

      for (final RunnerAgent extra in logins.findStatus()!.extraLogins) {
        if (extra.state != AgentLoginState.notLoggedIn ||
            !offeredAgents.contains(extra.agent)) {
          continue;
        }
        final Finder section = _findLoginSection(extra.subscription);
        await tapVisible(
          tester,
          find.descendant(of: section, matching: find.text(logInLabel)),
        );
        await pumpFrames(tester);

        expect(logins.findTerminal()!.subscription, extra.subscription);
        expect(
          find.descendant(of: section, matching: find.text(closeLabel)),
          findsOneWidget,
        );

        await logins.finishLogin();
        await pumpFrames(tester);
        expect(
          find.descendant(of: section, matching: find.text(loggedInText)),
          findsOneWidget,
        );
      }
    }
  });
}
