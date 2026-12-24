import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/agent_standing.dart';
import 'package:agent_orchestration/screens/settings.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/forms/choice_list_field.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/form_finders.dart';
import '../../support/random_inputs.dart';
import '../../support/random_runner_agents.dart';
import '../../support/runner_pages.dart';
import 'support/settings_screen_harness.dart';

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
      await pumpSettingsScreen(
        tester,
        size: randomWindowSize(random),
        dependencies: dependencies,
      );

      int addedCount = 0;
      for (final AgentKind agent in AgentKind.values) {
        final AgentStanding standing = findAgentStanding(
          agent: agent,
          runners: dependencies.runnerRepository.listRunners(),
        );
        addedCount += standing == AgentStanding.added ? 1 : 0;
        expect(findInSettingsScreen(find.text(agent.label)), findsOneWidget);
      }
      expect(
        find.widgetWithText(AppButton, addAgentLabel),
        findsNWidgets(AgentKind.values.length - addedCount),
      );
      expect(tester.takeException(), isNull);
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
