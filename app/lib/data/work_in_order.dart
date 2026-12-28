import 'dart:async';

final class WorkInOrder {
  Future<void> _lastWorkEnd = Future<void>.value();

  Future<void> run(Future<void> Function() work) async {
    final Future<void> earlierWorkEnd = _lastWorkEnd;
    final Completer<void> workEnd = Completer<void>();
    _lastWorkEnd = workEnd.future;

    await earlierWorkEnd;
    try {
      await work();
    } finally {
      workEnd.complete();
    }
  }

  Future<void> waitUntilIdle() async {
    final Future<void> awaitedWorkEnd = _lastWorkEnd;
    await awaitedWorkEnd;
    if (!identical(awaitedWorkEnd, _lastWorkEnd)) {
      await waitUntilIdle();
    }
  }
}
