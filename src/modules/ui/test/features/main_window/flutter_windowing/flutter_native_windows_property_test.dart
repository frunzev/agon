import 'dart:math';

import 'package:agent_orchestration/features/main_window/flutter_windowing/flutter_native_windows.dart';
import 'package:agent_orchestration/features/main_window/flutter_windowing/flutter_windowing_switch.dart';
import 'package:agent_orchestration/features/main_window/windows/native_windows.dart';
import 'package:agent_orchestration/features/main_window/windows/window_channel.dart';
import 'package:flutter/services.dart';
import 'package:flutter/src/foundation/_features.dart';
import 'package:flutter/src/widgets/_window.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'recording_windowing_owner.dart';

const int _largestWindowAddress = 1 << 32;
const int _largestSmallestSide = 500;
const int _largestExtraSide = 900;
const int _mostViews = 5;
const String _shownText = 'Window content';

NativeWindowShape _randomShape(Random random) {
  final Size smallestSize = Size(
    1.0 + random.nextInt(_largestSmallestSide),
    1.0 + random.nextInt(_largestSmallestSide),
  );
  return NativeWindowShape(
    title: randomText(random),
    size: Size(
      smallestSize.width + random.nextInt(_largestExtraSide),
      smallestSize.height + random.nextInt(_largestExtraSide),
    ),
    smallestSize: smallestSize,
  );
}

void _ignoreClosing(NativeWindow _) {}

NativeWindow _openRandomWindow(
  Random random, {
  ClosedWindowListener onClosed = _ignoreClosing,
}) {
  return FlutterNativeWindows().openWindow(
    shape: _randomShape(random),
    onClosed: onClosed,
  );
}

void _useOwner(WindowingOwner owner) {
  final WindowingOwner earlierOwner = WidgetsBinding.instance.windowingOwner;
  WidgetsBinding.instance.windowingOwner = owner;
  addTearDown(() => WidgetsBinding.instance.windowingOwner = earlierOwner);
}

void main() {
  setUp(turnOnFlutterWindowing);
  tearDown(() => isWindowingEnabled = false);

  test('test_turn_on_flutter_windowing_property_stays_on', () {
    for (int i = 0; i < propertyIterations; i += 1) {
      isWindowingEnabled = i.isEven;

      turnOnFlutterWindowing();

      expect(isWindowingEnabled, isTrue);
    }
  });

  testWidgets('test_open_window_property_keeps_the_asked_shape', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(8301);
    final RecordingWindowingOwner owner = RecordingWindowingOwner(tester.view);
    _useOwner(owner);

    for (int i = 0; i < propertyIterations; i += 1) {
      final NativeWindowShape shape = _randomShape(random);

      FlutterNativeWindows().openWindow(
        shape: shape,
        onClosed: _ignoreClosing,
      );

      final NativeWindowShape opened = owner.opened.last.shape;
      expect(opened.title, shape.title);
      expect(opened.size, shape.size);
      expect(opened.smallestSize, shape.smallestSize);
    }
  });

  testWidgets('test_show_content_property_the_content_is_in_the_window', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(8302);
    _useOwner(RecordingWindowingOwner(tester.view));

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final NativeWindow window = _openRandomWindow(random);
      final String shownText = '$_shownText ${random.nextInt(1000)}';

      await tester.pumpWidget(
        wrapWithView: false,
        FlutterNativeWindows().arrangeWindows(<Widget>[
          window.showContent(
            Text(shownText, textDirection: TextDirection.ltr),
          ),
        ]),
      );

      expect(
        find.descendant(
          of: find.byType(RegularWindow),
          matching: find.text(shownText),
        ),
        findsOneWidget,
      );
    }
  });

  test('test_arrange_windows_property_keeps_every_view_in_order', () {
    for (int viewCount = 0; viewCount < _mostViews; viewCount += 1) {
      final List<Widget> windowViews = <Widget>[
        for (int i = 0; i < viewCount; i += 1) SizedBox(key: ValueKey<int>(i)),
      ];

      final Widget arranged = FlutterNativeWindows().arrangeWindows(
        windowViews,
      );

      expect((arranged as ViewCollection).views, windowViews);
    }
  });

  testWidgets('test_bring_to_front_property_restores_then_activates', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(8303);
    final RecordingWindowingOwner owner = RecordingWindowingOwner(tester.view);
    _useOwner(owner);

    for (int i = 0; i < propertyIterations; i += 1) {
      _openRandomWindow(random).bringToFront();

      expect(owner.opened.last.requests, <String>[
        'minimized: false',
        'activate',
      ]);
    }
  });

  testWidgets('test_keep_on_top_property_names_the_method_and_window', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(8304);
    final List<MethodCall> calls = <MethodCall>[];
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      windowChannel,
      (MethodCall call) async {
        calls.add(call);
        return null;
      },
    );
    addTearDown(
      () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        windowChannel,
        null,
      ),
    );

    for (int i = 0; i < propertyIterations; i += 1) {
      final int windowAddress = 1 + random.nextInt(_largestWindowAddress - 1);
      _useOwner(
        pickOne(random, <WindowingOwner>[
          RecordingMacWindowingOwner(
            tester.view,
            windowAddress: windowAddress,
          ),
          RecordingLinuxWindowingOwner(
            tester.view,
            windowAddress: windowAddress,
          ),
        ]),
      );
      final NativeWindow window = _openRandomWindow(random);
      final Map<String, VoidCallback> placings = <String, VoidCallback>{
        'keepOnTop': window.keepOnTop,
        'stopKeepingOnTop': window.stopKeepingOnTop,
        'showAsPopup': window.showAsPopup,
      };
      final String method = pickOne(random, placings.keys.toList());
      calls.clear();

      placings[method]!();

      final MethodCall call = calls.single;
      expect(call.method, method);
      expect(call.arguments, <String, Object>{'window': windowAddress});
    }
  });

  testWidgets('test_keep_on_top_property_other_systems_refuse', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(8305);
    _useOwner(RecordingWindowingOwner(tester.view));

    for (int i = 0; i < propertyIterations; i += 1) {
      final NativeWindow window = _openRandomWindow(random);

      expect(window.keepOnTop, throwsUnsupportedError);
      expect(window.stopKeepingOnTop, throwsUnsupportedError);
      expect(window.showAsPopup, throwsUnsupportedError);
    }
  });

  testWidgets('test_close_property_only_the_closed_window_goes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(8307);
    final RecordingWindowingOwner owner = RecordingWindowingOwner(tester.view);
    _useOwner(owner);

    for (int i = 0; i < propertyIterations; i += 1) {
      owner.opened.clear();
      final List<NativeWindow> windows = <NativeWindow>[
        _openRandomWindow(random),
        _openRandomWindow(random),
      ];
      final int closedIndex = random.nextInt(windows.length);

      windows[closedIndex].close();

      for (int index = 0; index < windows.length; index += 1) {
        final List<String> requests = owner.opened[index].requests;
        expect(requests.contains('destroy'), index == closedIndex);
      }
    }
  });

  testWidgets('test_on_window_destroyed_property_tells_then_disposes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(8306);
    final RecordingWindowingOwner owner = RecordingWindowingOwner(tester.view);
    _useOwner(owner);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<NativeWindow> closedWindows = <NativeWindow>[];
      final NativeWindow window = _openRandomWindow(
        random,
        onClosed: closedWindows.add,
      );
      final RecordingWindowController controller = owner.opened.last;

      controller.delegate.onWindowDestroyed();

      expect(closedWindows, <NativeWindow>[window]);
      expect(controller.isDisposed, isFalse);
      tester.binding.scheduleFrame();
      await tester.pump();
      expect(controller.isDisposed, isTrue);
    }
  });
}
