import 'dart:math';

import 'package:agent_orchestration/features/devices/keep_backup/change_progress.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

typedef ShownProgress = ({bool isChanging, String? problem});

ShownProgress _describeProgress(ChangeProgress progress) {
  return (isChanging: progress.isChanging, problem: progress.problem);
}

String _randomExplanation(Random random) {
  return 'Refused ${randomWordPhrase(random)}';
}

void main() {
  test('test_track_change_progress_property_success_shows_changing_then_'
      'idle', () async {
    final Random random = seededRandom(73101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<ShownProgress> shown = <ShownProgress>[];
      final String changedValue = randomText(random);
      final bool isApplied = await trackChangeProgress(
        change: () async => changedValue,
        showProgress: (ChangeProgress progress) =>
            shown.add(_describeProgress(progress)),
      );

      expect(isApplied, isTrue);
      expect(shown, <ShownProgress>[
        (isChanging: true, problem: null),
        (isChanging: false, problem: null),
      ]);
    }
  });

  test('test_track_change_progress_property_refusal_shows_its_explanation_'
      'and_reports_not_applied', () async {
    final Random random = seededRandom(73102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<ShownProgress> shown = <ShownProgress>[];
      final String explanation = _randomExplanation(random);
      final bool isApplied = await trackChangeProgress(
        change: () async => throw PeopleFacingRefusal(explanation),
        showProgress: (ChangeProgress progress) =>
            shown.add(_describeProgress(progress)),
      );

      expect(isApplied, isFalse);
      expect(shown, <ShownProgress>[
        (isChanging: true, problem: null),
        (isChanging: false, problem: explanation),
      ]);
    }
  });

  test('test_track_change_progress_property_unexplained_problem_rethrows_'
      'after_showing_idle', () async {
    final Random random = seededRandom(73103);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<ShownProgress> shown = <ShownProgress>[];
      final StateError problem = StateError(randomText(random));

      await expectLater(
        trackChangeProgress(
          change: () async => throw problem,
          showProgress: (ChangeProgress progress) =>
              shown.add(_describeProgress(progress)),
        ),
        throwsA(same(problem)),
      );
      expect(shown, <ShownProgress>[
        (isChanging: true, problem: null),
        (isChanging: false, problem: null),
      ]);
    }
  });

  test('test_change_progress_refused_property_keeps_the_problem_and_is_'
      'not_changing', () {
    final Random random = seededRandom(73104);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String explanation = randomText(random);
      final ChangeProgress progress = ChangeProgress.refused(explanation);

      expect(progress.problem, explanation);
      expect(progress.isChanging, isFalse);
    }
  });
}
