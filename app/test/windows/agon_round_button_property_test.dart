import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/desktop/agon_pictures.dart';
import 'package:agent_orchestration/desktop/desktop_control.dart';
import 'package:agent_orchestration/desktop/desktop_question.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/startup/node_app_start.dart';
import 'package:agent_orchestration/startup/node_startup.dart';
import 'package:agent_orchestration/windows/agon_round_button.dart';
import 'package:agent_orchestration/windows/app_window_list.dart';
import 'package:agent_orchestration/windows/app_window_page.dart';
import 'package:agent_orchestration/windows/open_app_window.dart';
import 'package:flutter_test/flutter_test.dart';

import '../desktop/support/desktop_rig.dart';
import '../desktop/support/recording_desktop_surface.dart';
import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/gallery_startup.dart';
import '../support/random_inputs.dart';
import '../support/recording_native_windows.dart';

const int _sequences = 12;
const int _stepsPerSequence = 8;

final class _DesktopApp {
  _DesktopApp(this.rig);

  final DesktopRig rig;
  final RecordingDesktopSurface surface = RecordingDesktopSurface();
  final AppWindowList windowList = AppWindowList(
    nativeWindows: RecordingNativeWindows(),
  );
  late final NodeStartup startup = NodeStartup(
    startApp: _start,
    startAppAsNewDevice: _start,
    startAppOnOldCopy: _start,
    startAppOnRunningNode: _start,
    findOldCopy: findNoOldCopy,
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
    AgonRoundButton(
      startup: startup,
      surface: surface,
      windowList: windowList,
    ).start();
    startup.start();
    await settle();
  }

  Future<void> settle() async {
    await pumpEventQueue();
    await Future<void>.delayed(const Duration(milliseconds: 20));
  }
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
      await tester.runAsync(() async {
        final Random random = seededRandom(6501);
        final AgonPictures ready = await drawAgonPictures(
          RoundButtonLook.ready,
        );
        final AgonPictures private = await drawAgonPictures(
          RoundButtonLook.private,
        );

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
              ],
            );
            await change();
            await app.settle();

            final AgonPictures expected = app.control.isPrivate
                ? private
                : ready;
            expect(app.surface.showsRoundButton, app.control.isAllowed);
            if (app.control.isAllowed) {
              expect(
                app.surface.shownPictures!.roundButton,
                expected.roundButton,
              );
            }
          }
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
