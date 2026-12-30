import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/add_agent_dialog.dart';
import 'package:agent_orchestration/features/agents/connect_agent/agents_section.dart';
import 'package:agent_orchestration/features/agents/connect_agent/remove_subscription_dialog.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/agent_standing.dart';
import 'package:agent_orchestration/shared/data/rules/known_subscriptions.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/forms/choice_list_field.dart';
import 'package:agent_orchestration/shared/widgets/monogram.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';
import '../../../support/row_action_lines.dart';
import '../../../support/runner_pages.dart';
import '../../main_window/settings/support/settings_screen_harness.dart';

AppDependencies _buildDependencies(
  List<Runner> runners,
  List<PlaceOffer>? offers,
) {
  return replaceRepositories(
    buildGalleryDependencies(),
    deviceRepository: buildRunnerDevices(peerAddressProblem: null),
    runnerRepository: buildOfferingRunners(
      runners: runners,
      offers: offers,
      problem: null,
    ),
  );
}

void main() {
  testWidgets('test_agents_section_property_offers_what_is_not_added', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810131);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = _buildDependencies(
        randomReportingRunners(random),
        null,
      );
      final List<Runner> runners = dependencies.runnerRepository.listRunners();
      await pumpSettingsScreen(
        tester,
        size: randomWindowSize(random),
        dependencies: dependencies,
      );

      int addButtonCount = 0;
      int removeButtonCount = 0;
      for (final AgentKind agent in offeredAgents) {
        for (final AgentSubscription subscription in listKnownSubscriptions(
          agent,
          runners,
        )) {
          final bool isAdded =
              findAgentStanding(
                subscription: subscription,
                runners: runners,
              ) ==
              AgentStanding.added;
          final bool offersAnother = isAdded && subscription.isFirst;
          final bool isHeld = runners.any(
            (Runner runner) => runner.agents.any(
              (RunnerAgent listed) =>
                  listed.subscription == subscription &&
                  (!subscription.isFirst ||
                      listed.state == AgentLoginState.loggedIn ||
                      listed.state == AgentLoginState.unknown),
            ),
          );
          addButtonCount += offersAnother || !isAdded ? 1 : 0;
          removeButtonCount += isHeld ? 1 : 0;
          expect(
            findInSettingsScreen(find.text(subscription.label)),
            findsOneWidget,
          );
          if (subscription.isFirst) {
            expect(
              findInSettingsScreen(find.text(describeAnotherAgent(agent))),
              offersAnother ? findsOneWidget : findsNothing,
            );
          }
        }
      }
      for (final AgentKind agent in AgentKind.values) {
        if (!offeredAgents.contains(agent)) {
          expect(
            findInSettingsScreen(find.textContaining(agent.label)),
            findsNothing,
          );
        }
      }
      expect(
        find.widgetWithText(AppButton, addAgentLabel),
        findsNWidgets(addButtonCount),
      );
      expect(
        find.widgetWithText(AppButton, removeSubscriptionLabel),
        findsNWidgets(removeButtonCount),
      );
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_agents_section_property_rows_look_as_on_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810133);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpSettingsScreen(
        tester,
        size: desktopSize,
        dependencies: _buildDependencies(<Runner>[
          randomReportingRunner(random, thisRunnerDeviceId),
          ...randomReportingRunners(random),
        ], null),
      );

      final Finder section = find.byType(AgentsSection);
      final Finder letterBoxes = find.descendant(
        of: section,
        matching: find.byType(Monogram),
      );
      expect(letterBoxes, findsWidgets);
      for (final Element letterBox in letterBoxes.evaluate()) {
        expect(
          DefaultTextStyle.of(letterBox).style.color,
          letterBox.colors.inkMuted,
        );
      }
      expectActionsOnTheLineOfTheirRow(tester, section);
    }
  });

  testWidgets('test_add_agent_dialog_property_logs_in_only_on_this_computer', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810132);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = _buildDependencies(
        randomReportingRunners(random),
        const <PlaceOffer>[
          PlaceOffer(place: AgentPlace.localProcess, problem: null),
        ],
      );
      await pumpSettingsScreen(
        tester,
        size: desktopSize,
        dependencies: dependencies,
      );
      final Finder addButtons = find.widgetWithText(AppButton, addAgentLabel);
      if (addButtons.evaluate().isEmpty) {
        continue;
      }
      await tapVisible(tester, addButtons.first);
      await pumpFrames(tester);

      final int computerCount = tester
          .widget<ChoiceListField<Object?>>(
            find.byWidgetPredicate(
              (Object widget) => widget is ChoiceListField<Object?>,
            ),
          )
          .options
          .length;
      expect(computerCount, greaterThanOrEqualTo(1));
      expect(
        tester
            .widget<AppButton>(
              find.widgetWithText(AppButton, logInAndAddLabel),
            )
            .onPressed,
        isNotNull,
      );
      await tapVisible(tester, find.text(logInAndAddLabel));
      await pumpFrames(tester);
      expect(
        dependencies.agentLoginRepository.findTerminal()?.place,
        AgentPlace.localProcess,
      );

      await dependencies.agentLoginRepository.closeTerminal();
      await pumpFrames(tester);
      expect(find.byType(AddAgentDialog), findsNothing);
    }
  });
}
