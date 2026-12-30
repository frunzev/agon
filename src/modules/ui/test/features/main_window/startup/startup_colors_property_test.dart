import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup_gate.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/shared/data/repository/data_of_another_device.dart';
import 'package:agent_orchestration/shared/data/repository/device_to_pair_again.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_color_sets.dart';
import '../../../support/chosen_brightness.dart';
import '../../../support/fakes/fake_appearance_store.dart';
import '../../../support/random_inputs.dart';
import 'support/pending_app_starts.dart';

Widget _refuseStartedApp(Object _) => throw StateError('nothing started');

Object _randomProblem(Random random) {
  final String message = randomWordPhrase(random);
  return pickOne(random, <Object>[
    StateError(message),
    DeviceToPairAgain(message),
    DataOfAnotherDevice(message),
    AppServerUnreachable(message),
  ]);
}

Future<PendingAppStarts> _pumpWaitingGate(
  WidgetTester tester,
  Appearance chosenEarlier,
) async {
  final FakeAppearanceStore store = FakeAppearanceStore();
  await store.saveAppearance(chosenEarlier);
  final PendingAppStarts starts = PendingAppStarts();
  final NodeStartup startup = starts.buildStartup();
  startup.start();
  await tester.pumpWidget(
    NodeStartupGate(
      key: UniqueKey(),
      startup: startup,
      buildStartedApp: _refuseStartedApp,
    ),
  );

  await startup.loadAppearanceSetting(store);
  await tester.pump();
  return starts;
}

AppColors _readShownColors(WidgetTester tester, Finder shown) {
  return tester.element(shown).colors;
}

void main() {
  testWidgets('test_load_appearance_setting_property_colors_the_start_pages', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270301);
    addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      for (final Appearance chosen in Appearance.values) {
        final Brightness ofDevice = pickOne(random, Brightness.values);
        tester.platformDispatcher.platformBrightnessTestValue = ofDevice;
        final AppColors chosenColors = appColorsFor(
          findChosenBrightness(chosen, ofDevice: ofDevice),
        );
        final String reason = '$chosen on a $ofDevice device';

        final PendingAppStarts starts = await _pumpWaitingGate(tester, chosen);
        final AppColors waitingColors = _readShownColors(
          tester,
          find.byType(Text),
        );
        expect(waitingColors, chosenColors, reason: reason);

        starts.appStarts.last.completeError(_randomProblem(random));
        await tester.pump();
        final AppColors problemColors = _readShownColors(
          tester,
          find.text(retryStartupLabel),
        );
        expect(problemColors, chosenColors, reason: reason);
      }
    }
  });
}
