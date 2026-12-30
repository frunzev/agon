import 'dart:math';

import 'package:agent_orchestration/features/tasks/use_terminal/terminal_text.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_terminals.dart';

const double _widestArea = 20000;
const int _mostMissingLines = 6;
const TextStyle _style = TextStyle(fontSize: 13);
const TextStyle _cursorStyle = TextStyle(fontWeight: FontWeight.bold);

TerminalSize _fit(Size area) {
  return fitTerminalSize(
    area: area,
    style: _style,
    textScaler: TextScaler.noScaling,
  );
}

void main() {
  testWidgets('test_fit_terminal_size_property_stays_in_bounds_and_grows', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(66401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final double width = random.nextDouble() * _widestArea;
      final double height = random.nextDouble() * _widestArea;
      final TerminalSize small = _fit(Size(width, height));
      final TerminalSize large = _fit(Size(width * 2, height * 2));

      for (final int cells in <int>[
        small.columns,
        small.rows,
        large.columns,
        large.rows,
      ]) {
        expect(
          cells,
          inInclusiveRange(fewestTerminalCells, mostTerminalCells),
        );
      }
      expect(large.columns, greaterThanOrEqualTo(small.columns));
      expect(large.rows, greaterThanOrEqualTo(small.rows));
    }
  });

  test('test_build_terminal_text_property_shows_every_line_unchanged', () {
    final Random random = seededRandom(66402);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RunnerTerminal terminal = randomRunnerTerminal(
        random,
        isOpen: random.nextBool(),
      );
      final String shownText = buildTerminalText(
        terminal: terminal,
        cursorStyle: _cursorStyle,
      ).toPlainText(includePlaceholders: false);

      expect(shownText, terminal.lines.join('\n'));
    }
  });

  test('test_build_terminal_text_property_a_low_cursor_adds_blank_lines', () {
    final Random random = seededRandom(66404);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> lines = randomRunnerTerminal(
        random,
        isOpen: true,
      ).lines;
      final int missingLineCount = 1 + random.nextInt(_mostMissingLines);
      final RunnerTerminal terminal = RunnerTerminal(
        lines: lines,
        cursor: TerminalCursor(
          row: lines.length + missingLineCount - 1,
          textOffset: 0,
        ),
        version: 1,
        isOpen: true,
        problem: null,
      );

      final String shownText = buildTerminalText(
        terminal: terminal,
        cursorStyle: _cursorStyle,
      ).toPlainText(includePlaceholders: false);

      expect(shownText, '${lines.join('\n')}${'\n' * missingLineCount}');
    }
  });

  test('test_build_terminal_text_property_cursor_stands_at_its_place', () {
    final Random random = seededRandom(66403);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RunnerTerminal terminal = randomRunnerTerminal(
        random,
        isOpen: true,
      );
      final TextSpan text = buildTerminalText(
        terminal: terminal,
        cursorStyle: _cursorStyle,
      );
      final TerminalCursor cursor = terminal.cursor;
      final TextSpan beforeCursor = text.children!.first as TextSpan;
      final List<String> linesBefore = beforeCursor.text!.split('\n');

      expect(linesBefore, hasLength(cursor.row + 1));
      expect(linesBefore.last, hasLength(cursor.textOffset));
    }
  });
}
