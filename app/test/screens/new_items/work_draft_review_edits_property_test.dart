import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/schedule.dart';
import 'package:agent_orchestration/data/rules/unicode_white_space.dart';

import '../../bridge/support/hostile_texts.dart';
import '../../support/form_finders.dart';
import '../../support/random_inputs.dart';
import 'random_drafts.dart';
import 'support/random_work_form_pumps.dart';
import 'work_draft_form_scene.dart';
import 'work_draft_support.dart';

const List<String> _unreadableTimes = <String>[
  '',
  ' ',
  '9:00',
  '24:00',
  '12:60',
  '0900',
  'nine',
  '12:5',
  '١٢:٠٠',
  '12:00pm',
];

DraftedWork _randomTimedWork(Random random, DraftKind kind) {
  final DraftedWork work = randomListedWork(random, kind);
  final ScheduleTime at = _randomScheduleTime(random);
  final Schedule schedule = pickOne<Schedule>(random, <Schedule>[
    DailySchedule(at: at),
    WeeklySchedule(on: pickOne(random, Weekday.values), at: at),
  ]);
  return rebuildWork(
    work,
    title: work.title,
    projectId: work.projectId,
    schedule: schedule,
  );
}

ScheduleTime _randomScheduleTime(Random random) {
  return ScheduleTime(
    hour: random.nextInt(Duration.hoursPerDay),
    minute: random.nextInt(Duration.minutesPerHour),
  );
}

Future<WorkFormScene> _pumpRandomTimedJobForm(
  WidgetTester tester,
  Random random,
) {
  const DraftKind kind = DraftKind.job;
  return pumpWorkForm(
    tester,
    random: random,
    kind: kind,
    work: _randomTimedWork(random, kind),
  );
}

ScheduleTime _readReportedTime(DraftedItem item) {
  final Schedule? schedule = (item as DraftedWork).schedule;
  return switch (schedule) {
    DailySchedule(:final ScheduleTime at) => at,
    WeeklySchedule(:final ScheduleTime at) => at,
    _ => throw StateError('A timed draft lost its time: $schedule'),
  };
}

void main() {
  testWidgets('test_report_readable_work_property_titles_report_shown_work', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10501);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkFormScene scene = await pumpRandomHostileWorkForm(
        tester,
        random,
      );

      await enterFieldText(
        tester,
        label: workTitleLabel,
        text: 'Ship ${randomHostileText(random)}',
      );

      final String shownTitle = readWorkFieldText(tester, workTitleLabel);
      expect(scene.recorder.changedItems, isNotEmpty);
      expectSameWork(
        scene.recorder.changedItems.last,
        rebuildWork(
          scene.shownWork,
          title: trimUnicodeWhiteSpace(shownTitle),
          projectId: scene.shownWork.projectId,
          schedule: scene.shownWork.schedule,
        ),
      );
    }
  });

  testWidgets(
    'test_report_readable_work_property_unreadable_times_send_nothing',
    (WidgetTester tester) async {
      final Random random = seededRandom(10502);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final WorkFormScene scene = await _pumpRandomTimedJobForm(
          tester,
          random,
        );

        await enterFieldText(
          tester,
          label: workTimeLabel,
          text: pickOne(random, _unreadableTimes),
        );
        await enterFieldText(
          tester,
          label: workTitleLabel,
          text: 'Ship ${randomWordPhrase(random)}',
        );

        expect(scene.recorder.changedItems, isEmpty, reason: 'round $i');
        expect(tester.takeException(), isNull);
      }
    },
  );

  testWidgets('test_report_readable_work_property_readable_times_are_sent', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10503);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String typedTime = formatScheduleClock(
        _randomScheduleTime(random),
      );
      final WorkFormScene scene = await _pumpRandomTimedJobForm(
        tester,
        random,
      );

      await enterFieldText(
        tester,
        label: workTimeLabel,
        text: pickOne(random, _unreadableTimes),
      );
      await enterFieldText(tester, label: workTimeLabel, text: typedTime);

      final ScheduleTime reported = _readReportedTime(
        scene.recorder.changedItems.single,
      );
      expect(formatScheduleClock(reported), typedTime);
    }
  });
}
