import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

export 'package:agent_orchestration/shared/data/models/run.dart'
    show EarlierRound, RunNote;

EarlierRound decodeEarlierRound(Object? json) {
  final JsonObject fields = decodeObject(json);
  return EarlierRound(
    status: readField(fields, 'status', StepStatus.decode),
    startedAt: readOptionalField(fields, 'started_at', decodeMoment),
    finishedAt: readOptionalField(fields, 'finished_at', decodeMoment),
    result: readOptionalField(fields, 'result', decodeText),
    outcome: readOptionalField(fields, 'outcome', decodeText),
  );
}

JsonObject encodeEarlierRound(EarlierRound round) {
  return <String, Object?>{
    'status': round.status.wireName,
    'started_at': encodeOptionalMoment(round.startedAt),
    'finished_at': encodeOptionalMoment(round.finishedAt),
    'result': round.result,
    'outcome': round.outcome,
  };
}

RunNote decodeRunNote(Object? json) {
  final JsonObject fields = decodeObject(json);
  return RunNote(
    at: readField(fields, 'at', decodeMoment),
    text: readField(fields, 'text', decodeText),
  );
}

JsonObject encodeRunNote(RunNote note) {
  return <String, Object?>{'at': encodeMoment(note.at), 'text': note.text};
}
