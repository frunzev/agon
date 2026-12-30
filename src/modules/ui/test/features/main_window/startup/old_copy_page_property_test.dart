import 'dart:math';

import 'package:agent_orchestration/app.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/features/main_window/startup/use_old_copy_dialog.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/shared/data/repository/data_of_another_device.dart';
import 'package:agent_orchestration/shared/data/repository/device_to_pair_again.dart';
import 'package:agent_orchestration/shared/data/repository/device_without_account.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/presentation/runner_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/periodic_refresh.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_windows.dart';
import 'support/failing_startup_gate.dart';
import 'support/old_copy_answers.dart';
import 'support/pending_app_starts.dart';
import 'support/random_old_copies.dart';

const List<String> _choicesWithoutCopy = <String>[
  retryStartupLabel,
  enterPairingCodeLabel,
];
const int _mostRefusals = 3;
const int _mostEmptySearches = 3;
const int _mostTries = 3;

Object _randomOtherProblem(Random random) {
  final String message = randomWordPhrase(random);
  return pickOne(random, <Object>[
    PeopleFacingRefusal(message),
    DeviceToPairAgain(message),
    DataOfAnotherDevice(message),
    DeviceWithoutAccount(message),
  ]);
}

OldCopy? _pickKeptCopy(Random random) {
  return random.nextBool() ? randomOldCopy(random) : null;
}

Future<PendingAppStarts> _pumpUnreachable(
  WidgetTester tester,
  Random random,
) async {
  final PendingAppStarts starts = PendingAppStarts();
  await pumpGateFailingWith(
    tester,
    size: randomPhoneOrDesktopWindowSize(random),
    starts: starts,
    problem: AppServerUnreachable(randomWordPhrase(random)),
  );
  return starts;
}

void main() {
  testWidgets('test_old_copy_page_property_names_the_age_of_the_copy', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97511);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpUnreachable(tester, random);
      expect(find.text(useOldCopyLabel), findsNothing);
      final OldCopy copy = randomOldCopy(random);

      await answerOldCopySearch(tester, starts, copy);

      expect(tester.takeException(), isNull);
      expect(find.text(silentServerTitle), findsOneWidget);
      final String age = describeTimeSince(copy.savedAt, copy.seenAt);
      expect(find.textContaining(age), findsOneWidget);
      expect(find.text(retryStartupLabel), findsOneWidget);
      expect(find.text(useOldCopyLabel), findsOneWidget);
    }
  });

  testWidgets('test_build_unreachable_page_property_names_the_same_network', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97518);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpUnreachable(tester, random);
      expect(find.text(useOldCopyLabel), findsNothing);
      expect(find.textContaining(serverNetworkHint), findsOneWidget);

      await answerOldCopySearch(tester, starts, randomOldCopy(random));

      expect(find.text(useOldCopyLabel), findsOneWidget);
      expect(find.textContaining(serverNetworkHint), findsOneWidget);
    }
  });

  testWidgets('test_silent_server_page_property_offers_no_copy_without_one', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97515);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpUnreachable(tester, random);
      final int emptySearches = random.nextInt(_mostEmptySearches);
      for (int search = 0; search < emptySearches; search += 1) {
        await answerOldCopySearch(tester, starts, null);
      }

      expect(tester.takeException(), isNull);
      expect(find.text(silentServerTitle), findsOneWidget);
      final List<String> choices = <String>[
        for (final AppButton choice in tester.widgetList<AppButton>(
          find.byType(AppButton),
        ))
          choice.label,
      ];
      expect(choices, unorderedEquals(_choicesWithoutCopy));

      await tapStartupChoice(tester, retryStartupLabel);
      expect(starts.runningNodeStarts, hasLength(1));
      expect(starts.appStarts, hasLength(1));
    }
  });

  testWidgets('test_silent_server_page_property_no_try_starts_a_second_node', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97516);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpUnreachable(tester, random);
      final int tries = 1 + random.nextInt(_mostTries);
      for (int attempt = 1; attempt <= tries; attempt += 1) {
        await answerOldCopySearch(tester, starts, _pickKeptCopy(random));
        await tapStartupChoice(tester, retryStartupLabel);
        expect(starts.runningNodeStarts, hasLength(attempt));

        starts.runningNodeStarts.last.completeError(
          AppServerUnreachable(randomWordPhrase(random)),
        );
        await tester.pumpAndSettle();
        expect(find.text(silentServerTitle), findsOneWidget);
      }

      expect(starts.appStarts, hasLength(1));
    }
  });

  testWidgets('test_silent_server_page_property_the_app_opens_by_itself', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97517);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpUnreachable(tester, random);
      final int silentAnswers = random.nextInt(_mostEmptySearches);
      for (int answer = 0; answer < silentAnswers; answer += 1) {
        await answerOldCopySearch(tester, starts, _pickKeptCopy(random));
      }

      await answerThatServerIsBack(tester, starts);
      await tester.pump(refreshInterval);
      expect(starts.runningNodeStarts, hasLength(1));
      expect(starts.appStarts, hasLength(1));

      await finishLatestStart(tester, starts);
      expect(find.byType(AgentOrchestrationApp), findsOneWidget);
    }
  });

  testWidgets('test_old_copy_page_property_nothing_is_used_unconfirmed', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97512);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpUnreachable(tester, random);
      final OldCopy copy = randomOldCopy(random);
      await answerOldCopySearch(tester, starts, copy);

      final int refusals = random.nextInt(_mostRefusals);
      for (int refusal = 0; refusal < refusals; refusal += 1) {
        await tapStartupChoice(tester, useOldCopyLabel);
        expect(find.text(useOldCopyQuestion), findsOneWidget);
        await tapStartupChoice(tester, keepWaitingLabel);
        expect(find.text(useOldCopyQuestion), findsNothing);
      }
      expect(starts.oldCopyStarts, isEmpty);

      await tapStartupChoice(tester, useOldCopyLabel);
      expect(starts.oldCopyStarts, isEmpty);
      await confirmOldCopy(tester);

      expect(starts.oldCopyStarts, hasLength(1));
      expect(starts.appStarts, hasLength(1));
      expect(starts.newDeviceStarts, isEmpty);
    }
  });

  testWidgets('test_old_copy_page_property_the_question_ends_with_the_copy', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97513);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpUnreachable(tester, random);
      await answerOldCopySearch(tester, starts, randomOldCopy(random));
      if (random.nextBool()) {
        await tapStartupChoice(tester, useOldCopyLabel);
      }

      await answerOldCopySearch(tester, starts, null);

      expect(find.text(useOldCopyLabel), findsNothing);
      expect(find.text(useOldCopyQuestion), findsNothing);
      expect(find.text(retryStartupLabel), findsOneWidget);
      expect(starts.oldCopyStarts, isEmpty);
    }
  });

  testWidgets('test_old_copy_page_property_other_problems_never_look', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97514);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = PendingAppStarts();
      await pumpGateFailingWith(
        tester,
        size: randomPhoneOrDesktopWindowSize(random),
        starts: starts,
        problem: _randomOtherProblem(random),
      );

      await tester.pump(refreshInterval);

      expect(starts.oldCopySearches, isEmpty);
      expect(find.text(useOldCopyLabel), findsNothing);
    }
  });
}
