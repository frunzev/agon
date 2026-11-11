import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/widgets/compact_page_header.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

import '../support/hovered_cursor.dart';
import '../support/random_inputs.dart';
import '../support/widget_harness.dart';

const String _actionLabel = 'Header action';
const int _longestTitleRepeat = 12;

String _randomLongText(Random random, String prefix) {
  final int repeats = 1 + random.nextInt(_longestTitleRepeat);
  final StringBuffer buffer = StringBuffer(prefix);
  for (int i = 0; i < repeats; i += 1) {
    buffer.write(' ${randomWordPhrase(random)} words');
  }
  return buffer.toString();
}

CompactPageHeader _buildHeader({
  required String title,
  required String summary,
}) {
  return CompactPageHeader(
    title: title,
    summary: summary,
    backLink: BackLink(label: 'Workflows', onPressed: () {}),
    actions: const <Widget>[Text(_actionLabel)],
  );
}

Future<void> _pumpWideHeader(
  WidgetTester tester, {
  required Random random,
  required CompactPageHeader header,
}) async {
  final double width = randomWidth(
    random,
    least: compactHeaderSingleRowMinimumWidth,
    most: widestWidth,
  );
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableOnPlatform(
    tester,
    width: width,
    platform: desktopPlatform,
    child: header,
  );
}

Finder _findHeaderText(String text) {
  return find.descendant(
    of: find.byType(CompactPageHeader),
    matching: find.text(text),
  );
}

void main() {
  testWidgets('test_compact_page_header_build_header_property_hovered_title_'
      'shows_it_in_full', (WidgetTester tester) async {
    final Random random = seededRandom(98107);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String title = _randomLongText(random, 'Title');
      await _pumpWideHeader(
        tester,
        random: random,
        header: _buildHeader(title: title, summary: 'Summary'),
      );

      final TestGesture mouse = await hoverOver(
        tester,
        _findHeaderText(title),
      );

      expect(find.text(title), findsNWidgets(2));
      await leaveHover(tester, mouse);
      expect(find.text(title), findsOneWidget);
    }
  });

  testWidgets('test_compact_page_header_build_header_property_hovered_'
      'summary_shows_it_in_full', (WidgetTester tester) async {
    final Random random = seededRandom(98108);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String summary = _randomLongText(random, 'Summary');
      await _pumpWideHeader(
        tester,
        random: random,
        header: _buildHeader(title: 'Title', summary: summary),
      );

      final TestGesture mouse = await hoverOver(
        tester,
        _findHeaderText(summary),
      );

      expect(find.text(summary), findsNWidgets(2));
      await leaveHover(tester, mouse);
      expect(find.text(summary), findsOneWidget);
    }
  });

  testWidgets('test_compact_page_header_build_header_property_actions_show_'
      'no_header_hint', (WidgetTester tester) async {
    final Random random = seededRandom(98109);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String title = _randomLongText(random, 'Title');
      final String summary = _randomLongText(random, 'Summary');
      await _pumpWideHeader(
        tester,
        random: random,
        header: _buildHeader(title: title, summary: summary),
      );

      final TestGesture mouse = await hoverOver(
        tester,
        find.text(_actionLabel),
      );

      expect(find.text(title), findsOneWidget);
      expect(find.text(summary), findsOneWidget);
      await leaveHover(tester, mouse);
    }
  });
}
