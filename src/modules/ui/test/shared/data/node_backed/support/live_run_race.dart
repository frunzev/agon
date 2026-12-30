import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../bridge/support/random_run_json.dart';
import 'live_watch_node.dart';
import 'node_command_names.dart';
import 'out_of_order_replies.dart';
import 'simulated_work_node.dart';
import 'task_repository_rig.dart';

const int _mostLines = 6;
const int _stepKindCount = 4;
const String _stepName = 'answer the question';
const String _lineKind = 'log_appended';
const String _messageKind = 'chat_appended';
const String _logField = 'log';
const String _chatField = 'chat';
const String _stepsField = 'steps';
const String _statusField = 'status';

WireRecord buildAgentAnswerJson(Random random) {
  final WireRecord message = randomChatMessageJson(random);
  message['author'] = 'agent';
  return message;
}

WireRecord _buildStatusEvent(String status) {
  return <String, Object?>{
    'kind': 'step_status_changed',
    'step_name': _stepName,
    _statusField: status,
  };
}

WireRecord _buildLineEvent(Random random, int number) {
  final WireRecord line = randomLogLineJson(random);
  line['text'] = 'line $number';
  return <String, Object?>{'kind': _lineKind, 'line': line};
}

List<WireRecord> _planEvents(Random random) {
  final int lineCount = random.nextInt(_mostLines + 1);
  final WireRecord answer = buildAgentAnswerJson(random);
  return <WireRecord>[
    _buildStatusEvent('running'),
    for (int number = 0; number < lineCount; number += 1)
      _buildLineEvent(random, number),
    <String, Object?>{'kind': _messageKind, 'message': answer},
    _buildStatusEvent('done'),
  ];
}

RunId _addWaitingRun(Random random, SimulatedWorkNode node) {
  final String taskId = addOneTimeTaskElsewhere(random, node);
  final String runId = node.addRunFromElsewhere(random, taskId);
  final WireRecord step = randomRunStepJson(random);
  step['name'] = _stepName;
  step[_statusField] = 'waiting';

  final WireRecord run = node.runs[runId]!;
  run[_statusField] = 'queued';
  run[_stepsField] = <Object?>[step];
  run[_logField] = <Object?>[];
  run[_chatField] = <Object?>[];
  return RunId(runId);
}

final class LiveRunRace {
  LiveRunRace._({
    required this.random,
    required this.node,
    required this.runId,
    required List<WireRecord> events,
  }) : _eventsToCome = events,
       _eventsBeforeTheLinkBreaks = random.nextInt(events.length + 1);

  final Random random;
  final SimulatedWorkNode node;
  final RunId runId;
  final List<WireRecord> _eventsToCome;
  final List<WireRecord> _eventsOnTheLink = <WireRecord>[];
  int _eventsBeforeTheLinkBreaks;
  int _handedLineCount = 0;
  int _arrivedLineCount = 0;
  int _openReadCount = 0;
  late final OutOfOrderReplyTransport _transport = OutOfOrderReplyTransport(
    answer: _answer,
    random: random,
  );
  late final SingleWorkspaceRepositories _repositories =
      buildSingleWorkspaceRepositories(
        channel: NodeCommandChannel(transport: _transport),
        livePollInterval: Duration.zero,
      );

  static Future<LiveRunRace> open(Random random) async {
    final SimulatedWorkNode node = SimulatedWorkNode(
      thisDeviceId: 'live-device',
    );
    final LiveRunRace race = LiveRunRace._(
      random: random,
      node: node,
      runId: _addWaitingRun(random, node),
      events: _planEvents(random),
    );
    await race._repositories.tasks.load();
    race._transport.isHoldingReplies = true;
    race._repositories.tasks.watchRun(race.runId);
    return race;
  }

  bool get isAgentAtWork => _eventsToCome.isNotEmpty;

  Run get shownRun => _repositories.tasks.findRun(runId);

  List<Object?> get writtenLines => _listWrittenTexts(_logField);

  List<Object?> get writtenMessages => _listWrittenTexts(_chatField);

  Future<void> takeRandomStep() async {
    switch (random.nextInt(_stepKindCount)) {
      case 0:
        _writeNextEvent();
      case 1:
        _carryNextEvent();
      case 2:
        unawaited(_readRun());
      default:
        _transport.releaseRandomReply();
    }
    await pumpEventQueue();
    _expectEveryArrivedLine();
  }

  Future<void> answerEveryRead() async {
    unawaited(_readRun());
    while (_openReadCount > 0) {
      _carryNextEvent();
      _transport.releaseRandomReply();
      await pumpEventQueue();
      _expectEveryArrivedLine();
    }
  }

  void close() {
    _repositories.tasks.dispose();
    _repositories.jobs.dispose();
  }

  String _answer(String inputJson) {
    if (readNodeCommandName(inputJson) == watchRunCommandName) {
      _arrivedLineCount = _handedLineCount;
      for (final WireRecord event
          in node.liveEvents[runId.value] ?? const <WireRecord>[]) {
        if (event['kind'] == _lineKind) {
          _handedLineCount += 1;
        }
      }
    }
    return node.answer(inputJson);
  }

  void _writeNextEvent() {
    final WireRecord event = _eventsToCome.removeAt(0);
    _recordAtTheServer(event);
    if (_eventsBeforeTheLinkBreaks > 0) {
      _eventsBeforeTheLinkBreaks -= 1;
      _eventsOnTheLink.add(event);
    }
  }

  void _recordAtTheServer(WireRecord event) {
    final WireRecord run = node.runs[runId.value]!;
    switch (event['kind']) {
      case _lineKind:
        (run[_logField]! as List<Object?>).add(event['line']);
      case _messageKind:
        (run[_chatField]! as List<Object?>).add(event['message']);
      default:
        final List<Object?> steps = run[_stepsField]! as List<Object?>;
        (steps.single! as WireRecord)[_statusField] = event[_statusField];
        run[_statusField] = event[_statusField];
    }
  }

  void _carryNextEvent() {
    if (_eventsOnTheLink.isEmpty) {
      return;
    }
    final WireRecord event = _eventsOnTheLink.removeAt(0);
    node.liveEvents.putIfAbsent(runId.value, () => <WireRecord>[]).add(event);
  }

  Future<void> _readRun() async {
    _openReadCount += 1;
    await _repositories.tasks.refreshRun(runId);
    _openReadCount -= 1;
  }

  List<Object?> _listWrittenTexts(String field) {
    final List<Object?> records =
        node.runs[runId.value]![field]! as List<Object?>;
    return <Object?>[
      for (final Object? record in records) (record! as WireRecord)['text'],
    ];
  }

  void _expectEveryArrivedLine() {
    final List<String> shownLines = <String>[
      for (final LogLine line in shownRun.log) line.text,
    ];
    expect(shownLines, writtenLines.take(shownLines.length));
    expect(shownLines.length, greaterThanOrEqualTo(_arrivedLineCount));
  }
}
