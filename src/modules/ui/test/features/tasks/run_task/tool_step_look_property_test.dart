import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/tool_step_view.dart';
import 'package:agent_orchestration/shared/chat/work_fold.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';

const double _lineHeight = 24;
const double _lineGap = 4;
const double _iconExtent = 14;
const double _tolerance = 0.5;

LogLine _randomShortLine(Random random, int minute) {
  return LogLine(
    at: DateTime.utc(2026, 11, 8, 10, minute),
    stepName: 'build',
    text: pickOne(random, const <String>['Ran ls', 'Edited a.md', 'Read b']),
    isError: random.nextBool(),
    toolActivity: null,
  );
}

void main() {
  testWidgets('test_tool_step_view_property_stands_as_on_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270281);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<LogLine> lines = <LogLine>[
        for (int minute = 0; minute < 2 + random.nextInt(3); minute += 1)
          _randomShortLine(random, minute),
      ];
      await pumpAtRandomWidth(
        tester,
        random,
        child: WorkFold.open(
          title: 'Work',
          lines: <Widget>[
            for (final LogLine line in lines) ToolStepView(line: line),
          ],
        ),
      );

      final Finder steps = find.byType(ToolStepView);
      for (int index = 0; index < lines.length; index += 1) {
        final Finder step = steps.at(index);
        final Rect place = tester.getRect(step);
        final Finder icon = find.descendant(
          of: step,
          matching: find.byType(AppIcon),
        );
        final RichText time = tester.widget(
          find.descendant(
            of: find.text(formatClockTime(lines[index].at)),
            matching: find.byType(RichText),
          ),
        );
        expect(place.height, _lineHeight);
        expect(tester.getSize(icon), const Size.square(_iconExtent));
        expect(
          tester.getCenter(icon).dy,
          closeTo(place.center.dy, _tolerance),
        );
        expect(
          time.text.style?.fontFamily,
          AppTextStyles.monospace.fontFamily,
        );

        if (index > 0) {
          final Rect earlier = tester.getRect(steps.at(index - 1));
          expect(place.top - earlier.bottom, closeTo(_lineGap, _tolerance));
        }
      }
    }
  });
}
