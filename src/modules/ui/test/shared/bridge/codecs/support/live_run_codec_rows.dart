import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/live_run_values.dart';

import '../../support/random_live_json.dart';
import 'codec_rows.dart';

const List<EncodableRow> liveRunConstructorRows = <EncodableRow>[
  EncodableRow(
    typeName: 'run_event',
    buildJson: randomRunEventJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'step_status_changed',
    buildJson: randomStepStatusChangedJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'log_appended',
    buildJson: randomLogAppendedJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'chat_appended',
    buildJson: randomChatAppendedJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'session_started',
    buildJson: randomSessionStartedJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'worktree_created',
    buildJson: randomWorktreeCreatedJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'link_changed',
    buildJson: randomLinkChangedJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'run_failed',
    buildJson: randomRunFailedJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'step_result_recorded',
    buildJson: randomStepResultRecordedJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'messages_read',
    buildJson: randomMessagesReadJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'slash_commands_listed',
    buildJson: randomSlashCommandsListedJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'question_asked',
    buildJson: randomQuestionAskedJson,
    decode: RunEvent.fromJson,
  ),
  EncodableRow(
    typeName: 'run_finished',
    buildJson: randomRunFinishedJson,
    decode: RunEvent.fromJson,
  ),
];

const List<EncodableRow> liveRunEncodableRows = <EncodableRow>[
  EncodableRow(
    typeName: 'watch_view',
    buildJson: randomWatchViewJson,
    decode: WatchView.fromJson,
  ),
];

Object? randomStepStatusChangedJson(Random random) {
  return _randomRunEventJsonOfKind<StepStatusChanged>(random);
}

Object? randomLogAppendedJson(Random random) {
  return _randomRunEventJsonOfKind<LogAppended>(random);
}

Object? randomChatAppendedJson(Random random) {
  return _randomRunEventJsonOfKind<ChatAppended>(random);
}

Object? randomSessionStartedJson(Random random) {
  return _randomRunEventJsonOfKind<SessionStarted>(random);
}

Object? randomWorktreeCreatedJson(Random random) {
  return _randomRunEventJsonOfKind<WorktreeCreated>(random);
}

Object? randomLinkChangedJson(Random random) {
  return _randomRunEventJsonOfKind<LinkChanged>(random);
}

Object? randomRunFailedJson(Random random) {
  return _randomRunEventJsonOfKind<RunFailed>(random);
}

Object? randomStepResultRecordedJson(Random random) {
  return _randomRunEventJsonOfKind<StepResultRecorded>(random);
}

Object? randomMessagesReadJson(Random random) {
  return _randomRunEventJsonOfKind<MessagesRead>(random);
}

Object? randomSlashCommandsListedJson(Random random) {
  return _randomRunEventJsonOfKind<SlashCommandsListed>(random);
}

Object? randomQuestionAskedJson(Random random) {
  return _randomRunEventJsonOfKind<QuestionAsked>(random);
}

Object? randomRunFinishedJson(Random random) {
  return _randomRunEventJsonOfKind<RunFinished>(random);
}

Object? _randomRunEventJsonOfKind<Kind extends RunEvent>(Random random) {
  return randomJsonOfKind<Kind>(
    random: random,
    buildJson: randomRunEventJson,
    decode: RunEvent.fromJson,
  );
}
