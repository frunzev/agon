import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/live_commands.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../support/hostile_texts.dart';
import '../support/random_live_json.dart';
import '../support/simple_command_properties.dart';
import 'support/command_reply_properties.dart';
import 'support/modelled_command_properties.dart';
import 'support/single_field_commands.dart';

const int _firstMemberSeed = 8630000;
const int _firstReplySeed = 8631000;
const int _nothingReplySeed = 8632000;

const List<ModelledCommandRow> _liveCommandRows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'watch_run_command',
    commandName: 'watch_run',
    build: _buildWatchRun,
  ),
  ModelledCommandRow(
    typeName: 'stop_watching_run_command',
    commandName: 'stop_watching_run',
    build: _buildStopWatchingRun,
  ),
];

const List<ReplyRow> _watchReplyRows = <ReplyRow>[
  ReplyRow(
    typeName: 'watch_run_command',
    commandName: 'watch_run',
    buildObjectJson: randomWatchViewJson,
    requiredFields: <String>['link', 'events'],
  ),
];

void main() {
  testModelledCommandRows(_liveCommandRows, _firstMemberSeed);
  testObjectReplyRows(_watchReplyRows, _firstReplySeed);
  testNothingReplyProperties(
    typeName: 'stop_watching_run_command',
    seed: _nothingReplySeed,
    buildCommand: findCommandShape('stop_watching_run').buildCommand,
  );
}

ModelledCommand _buildWatchRun(Random random) {
  final RunId runId = RunId(randomHostileText(random));
  return modelSingleFieldCommand<WatchRunCommand, RunId>(
    wireField: 'run_id',
    wireText: runId.value,
    givenField: runId,
    construct: (RunId runId) => WatchRunCommand(runId: runId),
    readField: (WatchRunCommand command) => command.runId,
  );
}

ModelledCommand _buildStopWatchingRun(Random random) {
  final RunId runId = RunId(randomHostileText(random));
  return modelSingleFieldCommand<StopWatchingRunCommand, RunId>(
    wireField: 'run_id',
    wireText: runId.value,
    givenField: runId,
    construct: (RunId runId) => StopWatchingRunCommand(runId: runId),
    readField: (StopWatchingRunCommand command) => command.runId,
  );
}
