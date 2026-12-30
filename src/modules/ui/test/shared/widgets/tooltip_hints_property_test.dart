import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/removable_tag.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/canvas_zoom_buttons.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/hovered_cursor.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const String _zoomOutHint = 'Zoom out';
const String _zoomInHint = 'Zoom in';

typedef _Hint = ({String symbol, String hint});

const List<_Hint> _zoomHints = <_Hint>[
  (symbol: zoomOutLabel, hint: _zoomOutHint),
  (symbol: zoomInLabel, hint: _zoomInHint),
];

Future<void> _pumpOnDesktop(WidgetTester tester, Widget child) async {
  useViewSize(tester, desktopSize);
  await tester.pumpWidget(const SizedBox.shrink());
  await tester.pumpWidget(
    wrapInApp(Center(child: child), platform: desktopPlatform),
  );
}

Widget _buildZoomButtons(List<String> presses) {
  return CanvasZoomButtons(
    onZoomOut: () => presses.add(_zoomOutHint),
    onZoomIn: () => presses.add(_zoomInHint),
    onFit: () => presses.add(fitLabel),
  );
}

String _randomTagLabel(Random random) {
  return 'tag-${random.nextInt(1 << 16)} ${randomWordPhrase(random)}'.trim();
}

void _expectEachZoomNameOnce() {
  for (final _Hint hint in _zoomHints) {
    expect(find.bySemanticsLabel(RegExp(hint.hint)), findsOneWidget);
  }
}

Future<String> _pumpRandomIgnoredTag(
  WidgetTester tester,
  Random random,
) async {
  final String label = _randomTagLabel(random);
  await _pumpOnDesktop(
    tester,
    RemovableTag(label: label, onRemoved: (String _) {}),
  );
  return label;
}

void main() {
  testWidgets('test_canvas_zoom_buttons_build_property_symbol_buttons_'
      'explain_themselves_on_hover', (WidgetTester tester) async {
    final Random random = seededRandom(98101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _Hint hovered = pickOne(random, _zoomHints);
      await _pumpOnDesktop(tester, _buildZoomButtons(<String>[]));
      expect(find.text(hovered.hint), findsNothing);

      final TestGesture mouse = await hoverOver(
        tester,
        find.text(hovered.symbol),
      );

      expect(find.text(hovered.hint), findsOneWidget);
      await leaveHover(tester, mouse);
      expect(find.text(hovered.hint), findsNothing);
    }
  });

  testWidgets('test_canvas_zoom_buttons_build_property_hints_never_block_'
      'the_press', (WidgetTester tester) async {
    final Random random = seededRandom(98102);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<String> presses = <String>[];
      final _Hint pressed = pickOne(random, _zoomHints);
      await _pumpOnDesktop(tester, _buildZoomButtons(presses));
      final TestGesture mouse = await hoverOver(
        tester,
        find.text(pressed.symbol),
      );

      await tester.tap(
        find.text(pressed.symbol),
        kind: PointerDeviceKind.mouse,
      );
      await pumpFrames(tester);

      expect(presses, <String>[pressed.hint]);
      await leaveHover(tester, mouse);
    }
  });

  testWidgets('test_canvas_zoom_buttons_build_property_each_name_is_heard_'
      'once_around_a_hover', (WidgetTester tester) async {
    final Random random = seededRandom(98103);
    final SemanticsHandle semantics = tester.ensureSemantics();

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _Hint hovered = pickOne(random, _zoomHints);
      await _pumpOnDesktop(tester, _buildZoomButtons(<String>[]));
      _expectEachZoomNameOnce();

      final TestGesture mouse = await hoverOver(
        tester,
        find.text(hovered.symbol),
      );
      await leaveHover(tester, mouse);

      _expectEachZoomNameOnce();
    }
    semantics.dispose();
  });

  testWidgets('test_removable_tag_build_property_remove_button_names_the_'
      'tag_on_hover', (WidgetTester tester) async {
    final Random random = seededRandom(98104);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String label = await _pumpRandomIgnoredTag(tester, random);
      final String hint = 'Remove $label';
      expect(find.text(hint), findsNothing);

      final TestGesture mouse = await hoverOver(tester, find.byType(InkWell));

      expect(find.text(hint), findsOneWidget);
      await leaveHover(tester, mouse);
      expect(find.text(hint), findsNothing);
    }
  });

  testWidgets('test_removable_tag_build_property_hint_never_blocks_removing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(98105);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String label = _randomTagLabel(random);
      final List<String> removed = <String>[];
      await _pumpOnDesktop(
        tester,
        RemovableTag(label: label, onRemoved: removed.add),
      );
      final TestGesture mouse = await hoverOver(tester, find.byType(InkWell));

      await tester.tap(find.byType(InkWell), kind: PointerDeviceKind.mouse);
      await pumpFrames(tester);

      expect(removed, <String>[label]);
      await leaveHover(tester, mouse);
    }
  });

  testWidgets('test_removable_tag_build_property_remove_is_heard_once_'
      'around_a_hover', (WidgetTester tester) async {
    final Random random = seededRandom(98106);
    final SemanticsHandle semantics = tester.ensureSemantics();

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String label = await _pumpRandomIgnoredTag(tester, random);
      expect(find.bySemanticsLabel('Remove $label'), findsOneWidget);

      final TestGesture mouse = await hoverOver(tester, find.byType(InkWell));
      await leaveHover(tester, mouse);

      expect(find.bySemanticsLabel('Remove $label'), findsOneWidget);
    }
    semantics.dispose();
  });
}
