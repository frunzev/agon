import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/desktop/support/desktop_rig.dart';
import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';
import 'support/desktop_windows.dart';

const int _mostCommands = 5;
const JsonObject _lookUp = <String, Object?>{'command': 'list_tasks'};

Finder _findStopButton(Finder window) {
  return find.descendant(of: window, matching: find.byTooltip(stopAgentLabel));
}

void main() {
  testWidgets('test_stop_property_each_window_stops_the_commands', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6708);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DesktopWindows windows = DesktopWindows(
        tester: tester,
        rig: await DesktopRig.openAllowed(),
      );
      await windows.open();
      await windows.openPopup();
      final List<Finder> places = <Finder>[windows.popup, windows.mainWindow];
      final Completer<Object?> firstLookUp = Completer<Object?>();
      final int commandCount = 2 + random.nextInt(_mostCommands);
      windows.agon.lookedUp = firstLookUp.future;
      windows.agon.answerNext(
        writeAgonReply('', List<JsonObject>.filled(commandCount, _lookUp)),
      );

      await windows.writeIn(pickOne(random, places), 'Look at the tasks');
      expect(windows.agon.lookUps, hasLength(1));
      await tester.tap(_findStopButton(pickOne(random, places)));
      firstLookUp.complete(null);
      await pumpFrames(tester);

      expect(windows.agon.lookUps, hasLength(1));
      for (final Finder place in places) {
        expect(_findStopButton(place), findsNothing);
      }
    }
  });
}
