import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/windows/agon_round_button.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_page.dart';
import 'package:agent_orchestration/features/main_window/windows/open_app_window.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/desktop/agon_pictures.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/desktop/support/desktop_rig.dart';
import '../../../shared/desktop/support/recording_desktop_surface.dart';
import '../../../support/app_color_sets.dart';
import '../../../support/app_harness.dart';
import '../../../support/chosen_brightness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery_startup.dart';
import '../../../support/random_inputs.dart';
import '../../../support/recording_native_windows.dart';

const int _sequences = 12;
const int _stepsPerSequence = 8;

typedef _ButtonKind = ({RoundButtonLook look, Brightness brightness});

final class _DesktopApp {
  _DesktopApp(this.rig);

  final DesktopRig rig;
  final RecordingDesktopSurface surface = RecordingDesktopSurface();
  final AppearanceSetting appearanceSetting = AppearanceSetting(
    FakeAppearanceStore(),
  );
  final AppWindowList windowList = AppWindowList(
    nativeWindows: RecordingNativeWindows(),
  );
  late final NodeStartup startup = NodeStartup(
    startApp: _start,
    startAppAsNewDevice: _start,
    startAppOnOldCopy: _start,
    startAppSettingDataAside: _start,
    startAppOnRunningNode: _start,
    findOldCopy: findNoOldCopy,
    openNetworkReach: openGalleryNetworkReach,
  );

  late final AgonRoundButton button = AgonRoundButton(
    startup: startup,
    surface: surface,
    windowList: windowList,
  );

  DesktopControl get control => rig.control;

  bool get showsPopup {
    return windowList.windows.any(
      (OpenAppWindow window) => window.page is AgonPopupPage,
    );
  }

  Future<StartedApp> _start() async {
    final AppDependencies dependencies = replaceRepositories(
      buildGalleryDependencies(),
      appearanceSetting: appearanceSetting,
      desktopGate: rig.gate,
    );
    return StartedApp(
      dependencies: dependencies,
      navigation: AppNavigation(
        initialRoute: const SectionRoute(AppSection.tasks),
      ),
      runningNode: null,
    );
  }

  Future<void> open() async {
    button.start();
    startup.start();
    await settle();
  }

  Future<void> settle() async {
    await pumpEventQueue();
    await Future<void>.delayed(const Duration(milliseconds: 20));
  }
}

Future<Map<_ButtonKind, AgonPictures>> _drawAllPictures() async {
  final Map<_ButtonKind, AgonPictures> pictures =
      <_ButtonKind, AgonPictures>{};
  for (final RoundButtonLook look in RoundButtonLook.values) {
    for (final Brightness brightness in Brightness.values) {
      final _ButtonKind kind = (look: look, brightness: brightness);
      pictures[kind] = await drawAgonPictures(look, appColorsFor(brightness));
    }
  }
  return pictures;
}

_ButtonKind _findExpectedKind(_DesktopApp app, Brightness ofDevice) {
  return (
    look: app.control.isPrivate
        ? RoundButtonLook.private
        : RoundButtonLook.ready,
    brightness: findChosenBrightness(
      app.appearanceSetting.appearance,
      ofDevice: ofDevice,
    ),
  );
}

DesktopQuestion _randomQuestion(Random random) {
  return DesktopQuestion(
    title: randomText(random),
    detail: randomText(random),
    place: randomText(random),
  );
}

void main() {
  testWidgets(
    'test_agon_round_button_property_it_shows_exactly_while_allowed',
    (WidgetTester tester) async {
      final TestPlatformDispatcher device = tester.platformDispatcher;
      addTearDown(device.clearPlatformBrightnessTestValue);

      await tester.runAsync(() async {
        final Random random = seededRandom(6501);
        final Map<_ButtonKind, AgonPictures> pictures =
            await _drawAllPictures();

        for (int i = 0; i < _sequences; i += 1) {
          final _DesktopApp app = _DesktopApp(await DesktopRig.open());
          await app.open();
          expect(app.surface.showsRoundButton, isFalse);
          expect(app.surface.accessRequests, 0);

          for (int step = 0; step < _stepsPerSequence; step += 1) {
            final FutureOr<void> Function() change = pickOne(
              random,
              <FutureOr<void> Function()>[
                app.control.allow,
                app.control.forbid,
                app.control.turnPrivateOn,
                app.control.turnPrivateOff,
                () => app.appearanceSetting.choose(
                  pickOne(random, Appearance.values),
                ),
                () => device.platformBrightnessTestValue = pickOne(
                  random,
                  Brightness.values,
                ),
              ],
            );
            await change();
            await app.settle();

            final _ButtonKind expectedKind = _findExpectedKind(
              app,
              device.platformBrightness,
            );
            final AgonPictures expected = pictures[expectedKind]!;
            expect(app.surface.showsRoundButton, app.control.isAllowed);
            if (app.control.isAllowed) {
              final AgonPictures shown = app.surface.shownPictures!;
              expect(shown.roundButton, expected.roundButton);
              expect(shown.cursor, expected.cursor);
            }
          }
          tester.binding.removeObserver(app.button);
        }
      });
    },
  );

  testWidgets(
    'test_agon_round_button_property_the_popup_follows_presses_and_questions',
    (WidgetTester tester) async {
      await tester.runAsync(() async {
        final Random random = seededRandom(6502);

        for (int i = 0; i < _sequences; i += 1) {
          final _DesktopApp app = _DesktopApp(await DesktopRig.openAllowed());
          await app.open();

          final int presses = random.nextInt(5);
          for (int press = 0; press < presses; press += 1) {
            app.surface.pressRoundButton();
          }
          expect(app.showsPopup, presses.isOdd);

          unawaited(app.control.ask(_randomQuestion(random)));
          expect(app.showsPopup, isTrue);

          await app.control.forbid();
          await app.settle();
          expect(app.showsPopup, isFalse);
        }
      });
    },
  );

  testWidgets(
    'test_agon_round_button_property_the_popup_gives_way_to_an_approved_step',
    (WidgetTester tester) async {
      await tester.runAsync(() async {
        final Random random = seededRandom(6503);

        for (int i = 0; i < _sequences; i += 1) {
          final _DesktopApp app = _DesktopApp(await DesktopRig.openAllowed());
          await app.open();
          if (random.nextBool()) {
            app.surface.pressRoundButton();
          }

          for (int step = 0; step < _stepsPerSequence; step += 1) {
            final DesktopQuestion question = _randomQuestion(random);
            unawaited(app.control.ask(question));
            expect(app.showsPopup, isTrue);

            final DesktopAnswer answer = pickOne(random, DesktopAnswer.values);
            switch (answer) {
              case DesktopAnswer.approved:
                app.control.approve(question);
              case DesktopAnswer.denied:
                app.control.deny(question);
              case DesktopAnswer.withdrawn:
                app.control.withdrawQuestion();
            }
            expect(app.showsPopup, answer != DesktopAnswer.approved);
          }
        }
      });
    },
  );
}
