import 'dart:math';

import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';

import '../shared/bridge/support/random_typed_values.dart';
import 'random_inputs.dart';

const int _largestSide = 1000;
const int _mostLines = 12;
const int _largestVersion = 1 << 20;

TerminalSize randomTerminalSize(Random random) {
  return TerminalSize(
    columns: 1 + random.nextInt(_largestSide),
    rows: 1 + random.nextInt(_largestSide),
  );
}

TerminalPlace randomTerminalPlace(Random random) {
  if (random.nextBool()) {
    return TerminalPlace.homeOf(randomDeviceId(random));
  }
  return TerminalPlace.taskFolder(
    runnerId: randomDeviceId(random),
    runId: randomRunId(random),
  );
}

RunnerTerminal randomRunnerTerminal(Random random, {required bool isOpen}) {
  final List<String> lines = <String>[
    for (int i = 0; i <= random.nextInt(_mostLines); i += 1)
      randomText(random),
  ];
  final int cursorRow = random.nextInt(lines.length);
  return RunnerTerminal(
    lines: lines,
    cursor: TerminalCursor(
      row: cursorRow,
      textOffset: random.nextInt(lines[cursorRow].length + 1),
    ),
    version: 1 + random.nextInt(_largestVersion),
    isOpen: isOpen,
    problem: random.nextBool() ? randomText(random) : null,
  );
}
