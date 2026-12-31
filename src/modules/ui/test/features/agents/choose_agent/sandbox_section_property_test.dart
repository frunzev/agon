import 'dart:math';

import 'package:agent_orchestration/features/agents/choose_agent/sandbox_section.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/runner_pages.dart';
import '../../../support/sandbox_choices.dart';
import '../../../support/widget_harness.dart';

Future<FakeRunnerRepository> _openSection(
  WidgetTester tester,
  Random random,
  List<PlaceOffer> offers,
) async {
  final FakeRunnerRepository runners = buildOfferingRunners(
    runners: const <Runner>[],
    offers: offers,
    problem: null,
  );
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(
    tester,
    width: randomWidth(random, least: narrowestWidth, most: widestWidth),
    child: ListenableBuilder(
      listenable: runners,
      builder: (BuildContext _, Widget? _) => SandboxSection(
        offers: runners.findThisDeviceOffers()!,
        runnerRepository: runners,
      ),
    ),
  );
  return runners;
}

Future<void> _press(WidgetTester tester, String label) async {
  await tapVisible(tester, find.text(label));
  await pumpFrames(tester);
}

Set<AgentPlace> _readPlaces(FakeRunnerRepository runners) {
  return findOfferedPlaces(runners.findThisDeviceOffers()!);
}

void main() {
  testWidgets('test_sandbox_section_property_the_switch_tells_the_truth', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(108101);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<PlaceOffer> offers = randomPlaceOffers(random);

      await _openSection(tester, random, offers);

      final bool isOff = findOfferedPlaces(offers)
          .contains(AgentPlace.localProcess);
      expect(findSandboxSwitch(tester), !isOff);
      expect(find.text(sandboxOnText), isOff ? findsNothing : findsOneWidget);
      for (final String warning in <String>[
        sandboxOffTitle,
        sandboxDangerTitle,
        sandboxDangerText,
      ]) {
        expect(find.text(warning), isOff ? findsOneWidget : findsNothing);
      }
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_sandbox_section_property_the_question_always_warns', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(108102);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<PlaceOffer> offers = randomPlaceOffers(random);
      final FakeRunnerRepository runners = await _openSection(
        tester,
        random,
        offers,
      );

      await tapVisible(
        tester,
        find.bySemanticsLabel(sandboxQuestionLabel).first,
      );
      await pumpFrames(tester);

      expect(find.text(sandboxMeaningText), findsOneWidget);
      expect(find.text(sandboxDangerTitle), findsWidgets);
      expect(find.text(sandboxDangerText), findsWidgets);
      await _press(tester, closeSandboxHelpLabel);
      expect(find.text(sandboxMeaningText), findsNothing);
      expect(_readPlaces(runners), findOfferedPlaces(offers));
    }
  });

  testWidgets('test_sandbox_section_property_off_only_after_a_clear_yes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(108103);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool confirms = random.nextBool();
      final FakeRunnerRepository runners = await _openSection(
        tester,
        random,
        <PlaceOffer>[
          for (final AgentPlace place in sandboxOnlyPlaces)
            PlaceOffer(place: place, problem: null),
        ],
      );

      await tapSandboxSwitch(tester);
      expect(find.text(turnSandboxOffTitle), findsOneWidget);
      expect(find.text(sandboxDangerTitle), findsOneWidget);
      expect(_readPlaces(runners), findSwitchedPlaces(isOn: true));
      await _press(
        tester,
        confirms ? turnSandboxOffLabel : keepSandboxOnLabel,
      );

      expect(_readPlaces(runners), findSwitchedPlaces(isOn: !confirms));
      expect(findSandboxSwitch(tester), !confirms);
    }
  });

  testWidgets('test_sandbox_section_property_on_again_with_one_press', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(108104);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeRunnerRepository runners = await _openSection(
        tester,
        random,
        <PlaceOffer>[
          if (random.nextBool())
            const PlaceOffer(place: AgentPlace.container, problem: null),
          const PlaceOffer(place: AgentPlace.localProcess, problem: null),
        ],
      );

      await tapSandboxSwitch(tester);

      expect(find.text(turnSandboxOffTitle), findsNothing);
      expect(_readPlaces(runners), findSwitchedPlaces(isOn: true));
      expect(find.text(sandboxOffTitle), findsNothing);
    }
  });

  testWidgets('test_sandbox_section_property_a_problem_offers_the_set_up', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(108105);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String? problem = random.nextBool()
          ? 'problem $i ${randomWordPhrase(random)}'
          : null;
      final FakeRunnerRepository runners = await _openSection(
        tester,
        random,
        <PlaceOffer>[
          PlaceOffer(place: AgentPlace.container, problem: problem),
        ],
      );

      final Matcher shown = problem == null ? findsNothing : findsOneWidget;
      expect(find.text(setUpSandboxLabel), shown);
      if (problem != null) {
        expect(find.text(problem), findsOneWidget);
        await _press(tester, setUpSandboxLabel);
        expect(find.text(problem), findsNothing);
      }
      expect(findSandboxProblem(runners.findThisDeviceOffers()!), isNull);
    }
  });
}
