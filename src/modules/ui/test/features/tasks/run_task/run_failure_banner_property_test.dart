import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_pointer.dart';
import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_failure_banner.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../shared/bridge/support/node_json_primitives.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/random_page_windows.dart';

final DeviceNames _deviceNames = DeviceNames(galleryDevices);

DeviceId? _randomRunner(Random random) {
  return pickOne<DeviceId?>(random, <DeviceId?>[
    null,
    DeviceId(randomUuidText(random)),
    pickOne(random, galleryDevices).id,
    pickOne(random, galleryDevices).id,
  ]);
}

RunFailure _randomFailure(Random random) {
  return RunFailure(
    stepName: pickOne(random, <String>[
      'build-ios',
      'claude-code',
      randomHostileText(random),
    ]),
    runner: _randomRunner(random),
    reason: pickOne(random, <String>[
      randomHostileText(random),
      'error: ${'No signing certificate found. ' * 40}',
    ]),
    retryRunsOnSameRunner: random.nextBool(),
  );
}

String _describeRunner(DeviceId runner) {
  return _deviceNames.findName(runner) ?? shortenIdentifier(runner.value);
}

Future<void> _pumpBanner(
  WidgetTester tester, {
  required Random random,
  required RunFailure failure,
  required AgentLoginPointer? loginPointer,
}) async {
  await pumpPageInRandomWindow(
    tester,
    random: random,
    page: SingleChildScrollView(
      child: RunFailureBanner(
        failure: failure,
        deviceNames: _deviceNames,
        loginPointer: loginPointer,
      ),
    ),
  );
}

Future<RunFailure> _pumpRandomFailureWithoutPointer(
  WidgetTester tester,
  Random random,
) async {
  final RunFailure failure = _randomFailure(random);

  await _pumpBanner(
    tester,
    random: random,
    failure: failure,
    loginPointer: null,
  );
  return failure;
}

void main() {
  testWidgets('test_run_failure_banner_build_property_title_names_step_'
      'and_runner', (WidgetTester tester) async {
    final Random random = seededRandom(1141001);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunFailure failure = await _pumpRandomFailureWithoutPointer(
        tester,
        random,
      );

      expect(tester.takeException(), isNull);
      final DeviceId? runner = failure.runner;
      final String expectedTitle = runner == null
          ? '${failure.stepName} failed'
          : '${failure.stepName} failed on ${_describeRunner(runner)}';
      final NoticeBanner banner = tester.widget(find.byType(NoticeBanner));
      expect(banner.title, expectedTitle);
      expect(banner.tone, BannerTone.danger);
      expect(banner.icon, AppIconKind.alert);
    }
  });

  testWidgets('test_run_failure_banner_build_property_retry_note_tells_'
      'the_truth', (WidgetTester tester) async {
    final Random random = seededRandom(1141002);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunFailure failure = await _pumpRandomFailureWithoutPointer(
        tester,
        random,
      );

      final DeviceId? runner = failure.runner;
      final bool staysOnRunner =
          failure.retryRunsOnSameRunner && runner != null;
      final String expectedNote = staysOnRunner
          ? ' A retry runs on ${_describeRunner(runner)} too.'
          : '';
      final String reason = capitalizeFirstLetter(failure.reason);
      final String ending = reason.endsWith('.') ? '' : '.';
      expect(find.text('$reason$ending$expectedNote'), findsOneWidget);
    }
  });

  testWidgets('test_run_failure_banner_build_property_reason_begins_with_a_'
      'capital_letter', (WidgetTester tester) async {
    final Random random = seededRandom(1141003);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunFailure failure = await _pumpRandomFailureWithoutPointer(
        tester,
        random,
      );

      expect(tester.takeException(), isNull);
      expect(
        find.textContaining(capitalizeFirstLetter(failure.reason)),
        findsWidgets,
      );
      expect(find.byType(AppButton), findsNothing);
    }
  });

  testWidgets('test_run_failure_banner_build_property_login_pointer_'
      'offers_connecting', (WidgetTester tester) async {
    final Random random = seededRandom(1141004);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TapCounter connects = TapCounter();
      final bool canConnect = random.nextBool();
      final AgentLoginPointer pointer = AgentLoginPointer(
        hint: randomHostileText(random),
        onConnect: canConnect ? connects.countTap : null,
      );

      await _pumpBanner(
        tester,
        random: random,
        failure: _randomFailure(random),
        loginPointer: pointer,
      );

      expect(tester.takeException(), isNull);
      expect(
        find.text(pointer.hint),
        canConnect ? findsNothing : findsOneWidget,
      );
      final Finder connect = find.widgetWithText(
        AppButton,
        connectClaudeCodeLabel,
      );
      expect(connect, canConnect ? findsOneWidget : findsNothing);
      if (canConnect) {
        await tester.ensureVisible(connect);
        await tester.tap(connect);
        await tester.pump();
        expect(connects.count, 1);
      }
    }
  });
}
