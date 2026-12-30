import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/app.dart';
import 'package:agent_orchestration/features/main_window/startup/hosting_problem.dart';
import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_app_server_refusals.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_windows.dart';
import 'support/failing_startup_gate.dart';
import 'support/pending_app_starts.dart';

const String _problemTitle = 'This device could not start';
const int _largestRetries = 3;
const List<String> _nodeHostingProblems = <String>[
  'the app server cannot listen on port 8731: address in use',
  'the saved account record is damaged',
  'the app server cannot listen on port 1: permission denied',
];
const List<node.HostingProblemKind?> _hostingProblemKinds =
    <node.HostingProblemKind?>[...node.HostingProblemKind.values, null];

String _randomHostingText(Random random) {
  final String nodeProblem = pickOne(random, _nodeHostingProblems);
  return '$nodeProblem ${randomWordPhrase(random)}'.trim();
}

HostingProblem _randomHostingProblem(
  Random random, {
  required node.HostingProblemKind? kind,
}) {
  return HostingProblem(_randomHostingText(random), kind: kind);
}

HostingProblem _randomDamagedRecordProblem(Random random) {
  return _randomHostingProblem(
    random,
    kind: node.HostingProblemKind.recordDamaged,
  );
}

HostingProblem _randomAnyHostingProblem(Random random) {
  return _randomHostingProblem(
    random,
    kind: pickOne(random, _hostingProblemKinds),
  );
}

Finder _findProblem(HostingProblem problem) {
  return find.text(describeRefusalAsShown(problem.message));
}

Future<PendingAppStarts> _pumpGateFailingOnDamagedRecord(
  WidgetTester tester,
  Random random,
) async {
  final PendingAppStarts starts = PendingAppStarts();
  await pumpGateFailingWith(
    tester,
    size: randomPhoneOrDesktopWindowSize(random),
    starts: starts,
    problem: _randomDamagedRecordProblem(random),
  );
  return starts;
}

Future<void> _finishStartingTheApp(
  WidgetTester tester,
  Completer<StartedApp> start,
) async {
  start.complete(buildGalleryStartedApp(const SetupRoleRoute()));
  await tester.pump();
  await tester.pump();

  expect(tester.takeException(), isNull);
  expect(find.byType(AgentOrchestrationApp), findsOneWidget);
}

void main() {
  testWidgets('test_choose_set_up_again_action_property_only_a_damaged_'
      'record_offers_setting_up_again', (WidgetTester tester) async {
    final Random random = seededRandom(95301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Size size = randomPhoneOrDesktopWindowSize(random);
      final HostingProblem problem = _randomAnyHostingProblem(random);
      final PendingAppStarts starts = PendingAppStarts();

      await pumpGateFailingWith(
        tester,
        size: size,
        starts: starts,
        problem: problem,
      );

      final bool isDamaged =
          problem.kind == node.HostingProblemKind.recordDamaged;
      final String reason = 'size $size, kind ${problem.kind}';
      expect(tester.takeException(), isNull, reason: reason);
      expect(find.text(_problemTitle), findsOneWidget, reason: reason);
      expect(_findProblem(problem), findsOneWidget, reason: reason);
      expect(find.text(retryStartupLabel), findsOneWidget, reason: reason);
      expect(
        find.text(setUpDeviceAgainLabel),
        isDamaged ? findsOneWidget : findsNothing,
        reason: reason,
      );
      expect(starts.newDeviceStarts, isEmpty, reason: reason);
    }
  });

  testWidgets('test_choose_set_up_again_action_property_a_taken_port_'
      'offers_only_try_again', (WidgetTester tester) async {
    final Random random = seededRandom(95302);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final HostingProblem problem = _randomHostingProblem(
        random,
        kind: node.HostingProblemKind.portUnavailable,
      );
      final PendingAppStarts starts = PendingAppStarts();
      await pumpGateFailingWith(
        tester,
        size: randomPhoneOrDesktopWindowSize(random),
        starts: starts,
        problem: problem,
      );

      expect(_findProblem(problem), findsOneWidget);
      expect(find.text(setUpDeviceAgainLabel), findsNothing);
      await tester.tap(find.text(retryStartupLabel));
      await tester.pump();

      expect(tester.takeException(), isNull);
      expect(find.byType(StartupWaitingPage), findsOneWidget);
      expect(starts.appStarts, hasLength(2));
      expect(starts.newDeviceStarts, isEmpty);
    }
  });

  testWidgets('test_choose_set_up_again_action_property_set_up_again_'
      'starts_a_new_device_once', (WidgetTester tester) async {
    final Random random = seededRandom(95303);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpGateFailingOnDamagedRecord(
        tester,
        random,
      );

      await tapStartupChoice(tester, setUpDeviceAgainLabel);
      expect(starts.newDeviceStarts, isEmpty);
      await tapStartupChoice(tester, deleteDeviceDataLabel);
      expect(find.byType(StartupWaitingPage), findsOneWidget);
      await _finishStartingTheApp(tester, starts.newDeviceStarts.single);

      expect(starts.appStarts, hasLength(1));
      expect(starts.newDeviceStarts, hasLength(1));
    }
  });

  testWidgets('test_choose_set_up_again_action_property_only_the_latest_'
      'problem_decides', (WidgetTester tester) async {
    final Random random = seededRandom(95304);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpGateFailingOnDamagedRecord(
        tester,
        random,
      );
      final HostingProblem portProblem = _randomHostingProblem(
        random,
        kind: node.HostingProblemKind.portUnavailable,
      );

      await tester.tap(find.text(retryStartupLabel));
      await tester.pump();
      starts.appStarts.last.completeError(portProblem);
      await tester.pump();
      expect(_findProblem(portProblem), findsOneWidget);
      expect(find.text(setUpDeviceAgainLabel), findsNothing);

      final HostingProblem damagedProblem = _randomDamagedRecordProblem(
        random,
      );
      await tester.tap(find.text(retryStartupLabel));
      await tester.pump();
      starts.appStarts.last.completeError(damagedProblem);
      await tester.pump();

      expect(tester.takeException(), isNull);
      expect(_findProblem(damagedProblem), findsOneWidget);
      expect(find.text(setUpDeviceAgainLabel), findsOneWidget);
      expect(starts.newDeviceStarts, isEmpty);
    }
  });

  testWidgets('test_node_startup_gate_build_property_try_again_after_'
      'hosting_problems_starts_the_app', (WidgetTester tester) async {
    final Random random = seededRandom(95305);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int retries = random.nextInt(_largestRetries);
      final PendingAppStarts starts = PendingAppStarts();
      await pumpGateFailingWith(
        tester,
        size: randomPhoneOrDesktopWindowSize(random),
        starts: starts,
        problem: _randomAnyHostingProblem(random),
      );

      for (int retry = 0; retry < retries; retry += 1) {
        final HostingProblem problem = _randomAnyHostingProblem(random);
        await tester.tap(find.text(retryStartupLabel));
        await tester.pump();
        starts.appStarts.last.completeError(problem);
        await tester.pump();
        expect(_findProblem(problem), findsOneWidget);
      }
      await tester.tap(find.text(retryStartupLabel));
      await tester.pump();
      await _finishStartingTheApp(tester, starts.appStarts.last);

      expect(starts.appStarts, hasLength(retries + 2));
      expect(starts.newDeviceStarts, isEmpty);
    }
  });
}
