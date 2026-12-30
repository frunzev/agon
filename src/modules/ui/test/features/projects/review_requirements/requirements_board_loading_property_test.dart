import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/files_page_parts.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_messages.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirements_board.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/screens/planned_refusal.dart';
import '../browse_files/files_screen_repositories.dart';
import 'support/random_requirements.dart';
import 'support/requirement_board_steps.dart';
import 'support/requirements_board_rig.dart';

const String _refreshLabel = 'Refresh';
const String _noRepositoryTitle = 'No repos yet';
const String _noRunnerTitle = 'No runner has this repo';
const String _missingAddress = 'github.com/acme/without-runner';

List<String> _namesAt(RequirementsBoardRig rig, String address) {
  return <String>[
    for (final RequirementScenario scenario in listScenarios(
      rig.samplesByAddress[address]!,
    ))
      scenario.name,
  ];
}

Future<void> _chooseRepository(WidgetTester tester, String address) {
  return chooseOption<String?>(
    tester,
    fieldIndex: 0,
    label: describeRepositoryPath(address),
  );
}

Future<void> _answer(WidgetTester tester, Completer<void> held) async {
  held.complete();
  await settleBoard(tester);
}

void main() {
  testWidgets('test_choose_repository_property_shows_only_that_repository', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsBoardRig rig = await openRandomBoard(
        tester,
        random,
        repositoryCount: 2 + random.nextInt(2),
      );
      final RequirementScenario shown = readRows(tester).last.scenario;
      await chooseOption<String?>(tester, fieldIndex: 1, label: shown.feature);

      final String address = pickOne(random, rig.addresses.sublist(1));
      await _chooseRepository(tester, address);

      expect(tester.takeException(), isNull);
      expect(find.byType(SelectField<String?>), findsNWidgets(2));
      final Set<String> features = listFeatures(
        rig.samplesByAddress[address]!,
      );
      final List<String> expected = <String>[
        for (final RequirementScenario scenario in listScenarios(
          rig.samplesByAddress[address]!,
        ))
          if (!features.contains(shown.feature) ||
              scenario.feature == shown.feature)
            scenario.name,
      ];
      expect(readRowNames(tester), expected);
    }
  });

  testWidgets('test_refresh_property_late_answers_never_replace_newer_ones', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsBoardRig rig = await openRandomBoard(
        tester,
        random,
        repositoryCount: 2,
      );
      rig.files.heldOperations.add(FileOperation.open);
      await _chooseRepository(tester, rig.addresses.last);
      await _chooseRepository(tester, rig.addresses.first);
      final List<Completer<void>> held = rig.files.heldAnswers;
      expect(held.length, 2);

      await _answer(tester, held.last);
      final ExplainedRefusal refusal = randomExplainedRefusal(random);
      if (random.nextBool()) {
        rig.files.refusals[FileOperation.open] = refusal.problem;
      }
      await _answer(tester, held.first);

      expect(readRowNames(tester), _namesAt(rig, rig.addresses.first));
      expect(find.text(refusal.explanation), findsNothing);
    }
  });

  testWidgets('test_refresh_property_a_refusal_is_told_until_it_works', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730703);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsBoardRig rig = await openRandomBoard(
        tester,
        random,
        repositoryCount: 1,
      );
      final ExplainedRefusal refusal = randomExplainedRefusal(random);
      rig.files.refusals[pickOne(random, FileOperation.values)] =
          refusal.problem;

      await tapBoardButton(tester, _refreshLabel);
      expect(
        find.widgetWithText(FilesProblem, refusal.explanation),
        findsOneWidget,
      );
      expect(find.text(loadingText), findsNothing);
      expect(readRows(tester), isEmpty);

      rig.files.refusals.clear();
      await tapBoardButton(tester, _refreshLabel);
      expect(find.text(refusal.explanation), findsNothing);
      expect(readRowNames(tester), _namesAt(rig, rig.addresses.single));
    }
  });

  testWidgets('test_board_property_no_requirements_offers_to_ask_agon', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730707);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsBoardRig rig = RequirementsBoardRig(
        <String, List<RequirementSample>>{
          for (int count = 0; count <= random.nextInt(3); count += 1)
            'github.com/acme/new$count': <RequirementSample>[],
        },
      );
      await closeBoard(tester);
      await rig.pump(
        tester,
        width: randomBoardWidth(random),
        addresses: rig.addresses,
      );

      expect(tester.takeException(), isNull);
      expect(find.text(noRequirementsTitle), findsOneWidget);
      expect(find.byType(FilesProblem), findsNothing);
      await tapBoardButton(tester, 'Ask Agon');
      expect(rig.askedMessages, <String>[firstRequirementsMessage]);
    }
  });

  testWidgets('test_refresh_property_unexplained_problems_escape', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730704);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsBoardRig rig = await openRandomBoard(
        tester,
        random,
        repositoryCount: 1,
      );
      final FormatException problem = randomUnexplainedProblem(random);
      rig.files.refusals[pickOne(random, FileOperation.values)] = problem;

      final List<Object> escapedProblems = <Object>[];
      await runZonedGuarded<Future<void>>(
        () => tapBoardButton(tester, _refreshLabel),
        (Object escaped, StackTrace _) => escapedProblems.add(escaped),
      );

      expect(escapedProblems, <Object>[problem]);
      expect(find.textContaining(problem.message), findsNothing);
    }
  });

  testWidgets('test_dispose_property_late_answers_are_quiet', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730705);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsBoardRig rig = await openRandomBoard(
        tester,
        random,
        repositoryCount: 1,
      );
      final FileOperation operation = pickOne(random, FileOperation.values);
      rig.files.heldOperations.add(operation);
      await tapBoardButton(tester, _refreshLabel);
      expect(find.text(loadingText), findsOneWidget);
      if (i.isEven) {
        rig.files.refusals[operation] = randomExplainedRefusal(random).problem;
      }

      await closeBoard(tester);
      rig.files.releaseHeldAnswers();
      await settleBoard(tester);

      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_did_update_widget_property_follows_the_repositories', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730706);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsBoardRig rig = await openRandomBoard(
        tester,
        random,
        repositoryCount: 3,
      );
      final double width = randomBoardWidth(random);
      String? shownAddress = rig.addresses.first;

      for (int j = 0; j < rig.addresses.length; j += 1) {
        final List<String> kept = <String>[
          for (final String address in rig.addresses)
            if (random.nextBool()) address,
        ];
        await rig.pump(tester, width: width, addresses: kept);
        if (!kept.contains(shownAddress)) {
          shownAddress = kept.isEmpty ? null : kept.first;
        }

        expect(tester.takeException(), isNull);
        expect(
          find.text(_noRepositoryTitle),
          kept.isEmpty ? findsOneWidget : findsNothing,
        );
        expect(
          readRowNames(tester),
          shownAddress == null ? isEmpty : _namesAt(rig, shownAddress),
        );
      }
    }
  });

  testWidgets('test_build_property_tells_why_nothing_can_be_read', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730707);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsBoardRig rig = randomBoardRig(
        random,
        repositoryCount: 1,
      );
      final bool hasRepository = random.nextBool();
      await closeBoard(tester);
      await rig.pump(
        tester,
        width: randomBoardWidth(random),
        addresses: <String>[if (hasRepository) _missingAddress],
      );
      await tapBoardButton(tester, _refreshLabel);

      expect(tester.takeException(), isNull);
      expect(
        find.text(hasRepository ? _noRunnerTitle : _noRepositoryTitle),
        findsOneWidget,
      );
      expect(find.text(loadingText), findsNothing);
    }
  });
}
