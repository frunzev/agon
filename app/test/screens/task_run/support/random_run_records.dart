import 'dart:math';

import 'package:agent_orchestration/data/models/run.dart';

import '../../../bridge/support/hostile_texts.dart';
import '../../../support/random_inputs.dart';

const int _mostNotes = 6;
const String _longLogWord = 'xcodebuild-archive-output ';

String randomLogText(Random random) {
  return pickOne(random, <String>[
    randomHostileText(random),
    randomText(random),
    _longLogWord * (20 + random.nextInt(200)),
  ]);
}

List<RunNote> randomRunNotes(Random random) {
  final int count = random.nextInt(_mostNotes);
  return <RunNote>[
    for (int i = 0; i < count; i += 1)
      RunNote(at: randomUtcMoment(random), text: randomLogText(random)),
  ];
}
