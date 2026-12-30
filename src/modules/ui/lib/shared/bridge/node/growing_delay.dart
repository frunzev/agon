const Duration _firstDelay = Duration(seconds: 1);
const int _growth = 2;

final class GrowingDelay {
  GrowingDelay({required this.longest});

  final Duration longest;
  Duration _nextDelay = _firstDelay;

  Duration takeNext() {
    final Duration delay = _nextDelay < longest ? _nextDelay : longest;
    _nextDelay = delay * _growth;
    return delay;
  }

  void startOver() {
    _nextDelay = _firstDelay;
  }
}
