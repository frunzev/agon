import 'dart:math';

import 'package:agent_orchestration/data/models/old_copy.dart';

import '../../support/random_inputs.dart';

const int _oldestCopyInMinutes = 60 * 24 * 30;

OldCopy randomOldCopy(Random random) {
  final DateTime seenAt = randomUtcMoment(random);
  final Duration age = Duration(minutes: random.nextInt(_oldestCopyInMinutes));
  return OldCopy(savedAt: seenAt.subtract(age), seenAt: seenAt);
}
