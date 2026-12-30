import 'dart:math';

import 'package:agent_orchestration/features/tasks/use_terminal/terminal_body.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_panel.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_session.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/fresh_app_pumps.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_terminals.dart';
import '../../../support/recording_terminals.dart';
import '../../../support/watched_terminals.dart';

const String _arrowUpSequence = '\x1b[A';
const Offset _insideTheBlankEdge = Offset(8, -8);
const Offset _insideTheFirstLetter = Offset(4, 4);
const String _shownLine = 'ready';

WatchedTerminals _buildTerminals(String line) {
  return WatchedTerminals(
    FakeTerminalRepository(
      homeLines: <String>[line],
      taskLines: <String>[line],
    ),
  );
}

Offset _pickPressedPoint(WidgetTester tester, Random random) {
  if (random.nextBool()) {
    return tester.getBottomLeft(find.byType(TerminalBody)) +
        _insideTheBlankEdge;
  }
  final Finder shownText = find.textContaining(_shownLine, findRichText: true);
  return tester.getTopLeft(shownText.last) + _insideTheFirstLetter;
}

void main() {
  testWidgets('test_terminal_panel_property_names_the_runner_and_closes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(66501);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WatchedTerminals terminals = _buildTerminals(_shownLine);
      final String runnerName = 'runner ${randomText(random)}';
      int closeCount = 0;
      await pumpInFreshAppAtRandomWidth(
        tester,
        random: random,
        child: TerminalPanel(
          repository: terminals,
          place: randomTerminalPlace(random),
          runnerName: runnerName,
          onClosed: () => closeCount += 1,
        ),
      );
      await pumpFrames(tester);

      expect(find.text(runnerName), findsOneWidget);
      expect(terminals.openTerminals, hasLength(1));
      await tester.tap(find.bySemanticsLabel(closeTerminalLabel));
      expect(closeCount, 1);
      await tester.pumpWidget(const SizedBox.shrink());
      expect(terminals.openTerminals, isEmpty);
    }
  });

  testWidgets('test_terminal_body_property_shows_the_lines_and_the_end', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(66502);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String line = 'line ${randomText(random)}';
      final WatchedTerminals terminals = _buildTerminals(line);
      final TerminalSession session = TerminalSession(
        repository: terminals,
        place: randomTerminalPlace(random),
      );
      await pumpInFreshAppAtRandomWidth(
        tester,
        random: random,
        child: TerminalBody(session: session),
      );
      expect(find.text(openingTerminalText), findsOneWidget);
      await pumpFrames(tester);

      expect(find.textContaining(line, findRichText: true), findsWidgets);
      expect(find.text(endedTerminalText), findsNothing);
      await terminals.endEveryShell();
      await pumpFrames(tester);
      expect(find.text(endedTerminalText), findsOneWidget);

      await tester.pumpWidget(const SizedBox.shrink());
      session.dispose();
    }
  });

  testWidgets('test_terminal_body_property_a_tap_starts_typing_a_drag_not', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(66504);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WatchedTerminals terminals = _buildTerminals(_shownLine);
      final TerminalSession session = TerminalSession(
        repository: terminals,
        place: randomTerminalPlace(random),
      );
      await pumpInFreshAppAtRandomWidth(
        tester,
        random: random,
        child: TerminalBody(session: session),
      );
      await pumpFrames(tester);
      FocusManager.instance.primaryFocus?.unfocus();
      await tester.pump();

      final bool isDrag = random.nextBool();
      final double movedDistance = isDrag
          ? kTouchSlop + random.nextInt(100)
          : random.nextDouble() * (kTouchSlop - 1);
      final Offset pressedAt = _pickPressedPoint(tester, random);
      final TestGesture press = await tester.startGesture(pressedAt);
      await press.moveBy(Offset(movedDistance, 0));
      await press.up();
      await pumpFrames(tester);
      await tester.sendKeyEvent(LogicalKeyboardKey.arrowUp);
      await pumpFrames(tester);

      expect(
        terminals.openTerminals.single.typedKeys,
        isDrag ? isEmpty : _arrowUpSequence,
      );
      await tester.pumpWidget(const SizedBox.shrink());
      session.dispose();
    }
  });

  testWidgets('test_terminal_body_property_a_refusal_is_said', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(66503);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String reason = 'Because ${randomText(random)}';
      final TerminalSession session = TerminalSession(
        repository: RefusingTerminals(reason: reason),
        place: randomTerminalPlace(random),
      );
      await pumpInFreshAppAtRandomWidth(
        tester,
        random: random,
        child: TerminalBody(session: session),
      );
      await pumpFrames(tester);

      expect(find.textContaining(reason, findRichText: true), findsWidgets);
      expect(find.text(openingTerminalText), findsNothing);
      await tester.pumpWidget(const SizedBox.shrink());
      session.dispose();
    }
  });
}
