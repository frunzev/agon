import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';

import '../../../support/random_inputs.dart';
import 'support/value_equality_properties.dart';

const int _largestFewCells = 3;
const DeviceId _firstRunnerId = DeviceId('first-runner');
const RunId _firstRunId = RunId('first-run');
const List<DeviceId> _fewRunnerIds = <DeviceId>[
  _firstRunnerId,
  DeviceId('second-runner'),
];
const List<RunId?> _fewRunIds = <RunId?>[
  null,
  _firstRunId,
  RunId('second-run'),
];

TerminalPlace _buildPlace(DeviceId runnerId, RunId? runId) {
  if (runId == null) {
    return TerminalPlace.homeOf(runnerId);
  }
  return TerminalPlace.taskFolder(runnerId: runnerId, runId: runId);
}

void main() {
  testValueEqualityProperties(
    ValueEquality<TerminalSize>(
      typeName: 'terminal_size',
      seed: 692211,
      randomValue: (Random random) => TerminalSize(
        columns: 1 + random.nextInt(_largestFewCells),
        rows: 1 + random.nextInt(_largestFewCells),
      ),
      copyValue: (TerminalSize size) =>
          TerminalSize(columns: size.columns, rows: size.rows),
      haveSameFields: (TerminalSize first, TerminalSize second) =>
          first.columns == second.columns && first.rows == second.rows,
      otherKinds: const <Object>[TerminalPlace.homeOf(_firstRunnerId), 1],
    ),
  );

  testValueEqualityProperties(
    ValueEquality<TerminalPlace>(
      typeName: 'terminal_place',
      seed: 692221,
      randomValue: (Random random) => _buildPlace(
        pickOne(random, _fewRunnerIds),
        pickOne(random, _fewRunIds),
      ),
      copyValue: (TerminalPlace place) =>
          _buildPlace(place.runnerId, place.runId),
      haveSameFields: (TerminalPlace first, TerminalPlace second) =>
          first.runnerId == second.runnerId && first.runId == second.runId,
      otherKinds: const <Object>[
        _firstRunnerId,
        _firstRunId,
        TerminalSize(columns: 1, rows: 1),
      ],
    ),
  );
}
