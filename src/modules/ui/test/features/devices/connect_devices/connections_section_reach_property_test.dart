import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/planned_refusal.dart';
import '../../../support/screens/refusing_network_reach_repository.dart';
import '../../main_window/settings/support/network_reach_harness.dart';

const String _reachHint =
    'When off, only devices on the same network can connect, '
    'and no relay is used.';

void main() {
  testWidgets('test_connections_section_property_shows_the_saved_reach', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810401);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final NetworkReach saved = pickOne(random, NetworkReach.values);

      await pumpConnections(
        tester,
        random,
        networkReachRepository: FakeNetworkReachRepository(savedReach: saved),
      );

      final bool isOn = readNetworkReachToggle(tester).value;
      expect(isOn, saved == NetworkReach.anyNetwork);
      expect(find.text(_reachHint), findsOneWidget);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_connections_section_property_each_tap_saves_the_other', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810402);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeNetworkReachRepository repository = FakeNetworkReachRepository(
        savedReach: pickOne(random, NetworkReach.values),
      );
      await pumpConnections(
        tester,
        random,
        networkReachRepository: repository,
      );

      for (int j = 0; j < 1 + random.nextInt(3); j += 1) {
        final NetworkReach before = repository.savedReach;
        await tapNetworkReachToggle(tester);

        expect(repository.savedReach, isNot(before));
        final bool isOn = readNetworkReachToggle(tester).value;
        expect(isOn, repository.savedReach == NetworkReach.anyNetwork);
      }
    }
  });

  testWidgets('test_connections_section_property_a_refused_change_is_told', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810403);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ExplainedRefusal refusal = randomExplainedRefusal(random);
      final NetworkReach saved = pickOne(random, NetworkReach.values);
      final RefusingNetworkReachRepository repository =
          RefusingNetworkReachRepository(savedReach: saved)
            ..choiceRefusal.problem = refusal.problem;
      await pumpConnections(
        tester,
        random,
        networkReachRepository: repository,
      );

      await tapNetworkReachToggle(tester);

      expect(find.textContaining(refusal.explanation), findsOneWidget);
      final bool isOn = readNetworkReachToggle(tester).value;
      expect(isOn, saved == NetworkReach.anyNetwork);
    }
  });

  testWidgets('test_connections_section_property_never_guesses_the_reach', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810404);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ExplainedRefusal refusal = randomExplainedRefusal(random);
      final RefusingNetworkReachRepository repository =
          RefusingNetworkReachRepository(
            savedReach: pickOne(random, NetworkReach.values),
          )..readRefusal.problem = refusal.problem;

      await pumpConnections(
        tester,
        random,
        networkReachRepository: repository,
      );

      expect(findNetworkReachToggle(), findsNothing);
      expect(find.textContaining(refusal.explanation), findsOneWidget);
    }
  });

  testWidgets('test_connections_section_property_one_change_at_a_time', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810405);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final NetworkReach saved = pickOne(random, NetworkReach.values);
      final Completer<void> heldChoice = Completer<void>();
      final RefusingNetworkReachRepository repository =
          RefusingNetworkReachRepository(savedReach: saved)
            ..heldChoice = heldChoice;
      await pumpConnections(
        tester,
        random,
        networkReachRepository: repository,
      );

      await tapNetworkReachToggle(tester);

      expect(readNetworkReachToggle(tester).onChanged, isNull);
      expect(repository.savedReach, saved);

      heldChoice.complete();
      await tester.pump();
      await tester.pump();

      expect(repository.savedReach, isNot(saved));
      expect(readNetworkReachToggle(tester).onChanged, isNotNull);
      expect(repository.choiceRefusal.attempts, 1);
    }
  });
}
