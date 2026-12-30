import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agents_section.dart';
import 'package:agent_orchestration/features/agents/connect_agent/remove_subscription_dialog.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/agent_settings_steps.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/form_finders.dart';
import '../../../support/login_reporting_runners.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agent_login_repository.dart';
import '../../main_window/settings/support/settings_screen_harness.dart';

const int _mostExtras = 4;

List<AgentSubscription> _randomExtras(Random random) {
  final AgentKind agent = pickOne(random, offeredAgents);
  return <AgentSubscription>[
    for (int count = 0; count <= random.nextInt(_mostExtras); count += 1)
      AgentSubscription(agent, 2 + count),
  ];
}

ScriptedAgentLoginRepository _reportLoggedIn(List<AgentSubscription> extras) {
  return ScriptedAgentLoginRepository(
    status: AgentLoginStatus(
      claudeLogin: AgentLoginState.loggedIn,
      codexLogin: AgentLoginState.loggedIn,
      geminiLogin: AgentLoginState.loggedIn,
      containerCredential: null,
      extraLogins: <RunnerAgent>[
        for (final AgentSubscription extra in extras)
          RunnerAgent(
            agent: extra.agent,
            subscriptionNumber: extra.number,
            place: AgentPlace.localProcess,
            state: AgentLoginState.loggedIn,
          ),
      ],
    ),
  );
}

void main() {
  testWidgets('test_review_removal_property_only_a_confirmed_one_goes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1820401);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<AgentSubscription> extras = _randomExtras(random);
      final ScriptedAgentLoginRepository logins = _reportLoggedIn(extras)
        ..removedLogin = pickOne(random, RemovedLogin.values);
      final AppDependencies gallery = buildGalleryDependencies();
      await pumpSettingsScreen(
        tester,
        size: randomWindowSize(random),
        dependencies: replaceRepositories(
          gallery,
          agentLoginRepository: logins,
          runnerRepository: LoginReportingRunners(
            deviceId: gallery.deviceRepository.currentDevice().id,
            logins: logins,
          ),
        ),
      );
      final AgentSubscription reviewed = pickOne(random, extras);
      final bool isConfirmed = random.nextBool();

      await tapVisible(
        tester,
        findInAgentGroup(addedAgentsLabel, removeSubscriptionLabel).at(
          listAgentTitles(tester, addedAgentsLabel).indexOf(reviewed.label),
        ),
      );
      await pumpFrames(tester);
      expect(find.text(describeRemovalTitle(reviewed)), findsOneWidget);
      await tapVisible(
        tester,
        find.descendant(
          of: find.byType(RemoveSubscriptionDialog),
          matching: find.text(
            isConfirmed ? removeSubscriptionLabel : keepSubscriptionLabel,
          ),
        ),
      );
      await pumpFrames(tester);

      expect(
        <AgentSubscription>[
          for (final RunnerAgent extra in logins.findStatus()!.extraLogins)
            extra.subscription,
        ],
        <AgentSubscription>[
          for (final AgentSubscription extra in extras)
            if (!isConfirmed || extra != reviewed) extra,
        ],
      );
      expect(
        findInSettingsScreen(find.text(reviewed.label)),
        isConfirmed ? findsNothing : findsOneWidget,
      );
      final bool isToldMore =
          isConfirmed && logins.removedLogin == RemovedLogin.mayStayValid;
      expect(
        find.text(describeLeftLogin(reviewed)),
        isToldMore ? findsOneWidget : findsNothing,
      );
      expect(tester.takeException(), isNull);
    }
  });
}
