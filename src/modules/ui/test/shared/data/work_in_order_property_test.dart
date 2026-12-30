import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/work_in_order.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

const int _mostWorks = 6;

final class _HeldWork {
  _HeldWork({required this.isRefused});

  final bool isRefused;
  final Completer<void> _release = Completer<void>();
  bool hasBegun = false;

  Matcher get outcome {
    return isRefused ? throwsA(isA<PeopleFacingRefusal>()) : completes;
  }

  Future<void> run() async {
    hasBegun = true;
    await _release.future;
    if (isRefused) {
      throw PeopleFacingRefusal('This work is refused');
    }
  }

  void release() => _release.complete();
}

void main() {
  test('test_run_property_one_after_the_other_whatever_is_refused', () async {
    final Random random = seededRandom(2747601);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkInOrder order = WorkInOrder();
      final List<_HeldWork> works = <_HeldWork>[
        for (int work = random.nextInt(_mostWorks); work >= 0; work -= 1)
          _HeldWork(isRefused: random.nextBool()),
      ];
      final List<Future<void>> outcomes = <Future<void>>[
        for (final _HeldWork work in works)
          expectLater(order.run(work.run), work.outcome),
      ];

      for (final (int position, _HeldWork work) in works.indexed) {
        await pumpEventQueue();
        expect(
          works.where((_HeldWork other) => other.hasBegun),
          works.take(position + 1),
        );
        work.release();
      }
      await Future.wait(outcomes);
    }
  });

  test('test_wait_until_idle_property_later_work_is_awaited_too', () async {
    final Random random = seededRandom(2747602);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkInOrder order = WorkInOrder();
      final int laterWorkCount = random.nextInt(_mostWorks);
      _HeldWork running = _HeldWork(isRefused: false);
      unawaited(order.run(running.run));
      bool isIdle = false;
      final Future<void> waiting = order.waitUntilIdle().whenComplete(
        () => isIdle = true,
      );

      for (int work = 0; work < laterWorkCount; work += 1) {
        final _HeldWork next = _HeldWork(isRefused: false);
        unawaited(order.run(next.run));
        running.release();
        await pumpEventQueue();
        expect(isIdle, isFalse);
        running = next;
      }

      running.release();
      await waiting;
    }
  });
}
