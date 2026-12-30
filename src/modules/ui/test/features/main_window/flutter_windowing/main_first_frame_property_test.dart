import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/features/main_window/windows/window_channel.dart';
import 'package:agent_orchestration/main.dart' as app;
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/appearance_store.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter/src/foundation/_features.dart';
import 'package:flutter/src/widgets/_window.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../../../support/app_color_sets.dart';
import '../../../support/chosen_brightness.dart';
import '../../../support/random_inputs.dart';
import 'recording_windowing_owner.dart';

const MethodChannel _supportFolderChannel = MethodChannel(
  'plugins.flutter.io/path_provider',
);
const String _storedAppearanceKey = 'appearance';
const Map<String, Object> _nothingStored = <String, Object>{};
const int _mostHeldFrames = 4;

final class _LateAppearanceStore implements AppearanceStore {
  const _LateAppearanceStore(this._chosenAppearance);

  final Future<Appearance?> _chosenAppearance;

  @override
  Future<Appearance?> readAppearance() => _chosenAppearance;

  @override
  Future<void> saveAppearance(Appearance appearance) =>
      throw UnimplementedError();
}

Future<void> _prepareStart(
  WidgetTester tester, {
  required TargetPlatform platform,
  required Map<String, Object> storedPreferences,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  tester.binding.resetFirstFrameSent();
  SharedPreferences.setMockInitialValues(storedPreferences);
  debugDefaultTargetPlatformOverride = platform;
}

Future<void> _pumpHeldFrames(WidgetTester tester, Random random) async {
  final int heldFrames = 1 + random.nextInt(_mostHeldFrames);
  for (int i = 0; i < heldFrames; i += 1) {
    await tester.pump();
  }
}

Iterable<AppColors> _readWaitingPageColors() {
  final Iterable<Element> pages = find.byType(StartupWaitingPage).evaluate();
  return pages.map((Element page) => page.colors);
}

WindowingOwner _useTestWindows(WidgetTester tester) {
  isWindowingEnabled = true;
  final WindowingOwner earlierOwner = tester.binding.windowingOwner;
  tester.binding.windowingOwner = RecordingWindowingOwner(tester.view);
  tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
    windowChannel,
    (MethodCall _) async => null,
  );
  tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
    _supportFolderChannel,
    (MethodCall _) => Completer<Object?>().future,
  );
  return earlierOwner;
}

void _forgetTestWindows(WidgetTester tester, WindowingOwner earlierOwner) {
  debugDefaultTargetPlatformOverride = null;
  tester.binding.windowingOwner = earlierOwner;
  isWindowingEnabled = false;
  windowChannel.setMethodCallHandler(null);
  tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
    windowChannel,
    null,
  );
  tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
    _supportFolderChannel,
    null,
  );
}

void main() {
  tearDown(() => SharedPreferences.setMockInitialValues(_nothingStored));

  testWidgets('test_run_agon_property_first_frame_has_the_chosen_colors', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270401);
    final WindowingOwner earlierOwner = _useTestWindows(tester);
    final List<AppColors> sentColors = <AppColors>[];
    bool isWatchingFrames = true;
    addTearDown(() => isWatchingFrames = false);
    addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);
    tester.binding.addPersistentFrameCallback((Duration _) {
      if (isWatchingFrames && tester.binding.sendFramesToEngine) {
        sentColors.addAll(_readWaitingPageColors());
      }
    });

    for (final TargetPlatform platform in TargetPlatform.values) {
      for (final Appearance? chosen in <Appearance?>[
        null,
        ...Appearance.values,
      ]) {
        final Brightness ofDevice = pickOne(random, Brightness.values);
        final Completer<Appearance?> storedChoice = Completer<Appearance?>();
        tester.platformDispatcher.platformBrightnessTestValue = ofDevice;
        await _prepareStart(
          tester,
          platform: platform,
          storedPreferences: _nothingStored,
        );
        sentColors.clear();

        app.runAgon(_LateAppearanceStore(storedChoice.future));
        await _pumpHeldFrames(tester, random);
        storedChoice.complete(chosen);
        await tester.pump();
        await tester.pump();

        final AppColors chosenColors = appColorsFor(
          findChosenBrightness(
            chosen ?? defaultAppearance,
            ofDevice: ofDevice,
          ),
        );
        expect(sentColors.toSet(), <AppColors>{
          chosenColors,
        }, reason: '$chosen on a $ofDevice device, ${platform.name}');
      }
    }

    _forgetTestWindows(tester, earlierOwner);
  });

  testWidgets('test_main_property_unreadable_choice_still_shows_a_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270402);
    final WindowingOwner earlierOwner = _useTestWindows(tester);

    for (final TargetPlatform platform in TargetPlatform.values) {
      final String unknownAppearance = 'unknown ${randomText(random)}';
      final List<Object> problems = <Object>[];
      await _prepareStart(
        tester,
        platform: platform,
        storedPreferences: <String, Object>{
          _storedAppearanceKey: unknownAppearance,
        },
      );

      runZonedGuarded(
        app.main,
        (Object problem, StackTrace _) => problems.add(problem),
      );
      await tester.pump();
      await tester.pump();

      expect(tester.binding.sendFramesToEngine, isTrue);
      expect(find.byType(StartupProblemPage), findsWidgets);
      expect(problems.toString(), contains(unknownAppearance));
    }

    _forgetTestWindows(tester, earlierOwner);
  });
}
