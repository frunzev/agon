import 'dart:convert';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_writing_device.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';

const String _noteOpening = '[Agon app]\n';
const String _resultsField = 'results';
const String _askedAtField = 'asked_at';
const String _taskField = 'answer_from_the_agent_of';
const String _answerField = 'answer';
const int _longestReply = 20000;
const String _cutMark = '… (cut)';

final class AgonResult {
  const AgonResult({
    required this.command,
    required this.item,
    required this.reply,
    required this.problem,
    this.picture,
  });

  const AgonResult.withProblem({
    required this.command,
    required String this.problem,
  }) : item = null,
       reply = null,
       picture = null;

  final String command;
  final AgonItem? item;
  final Object? reply;
  final String? problem;
  final AttachedFile? picture;
}

sealed class AgonNote {
  const AgonNote();
}

final class AgonResultsNote extends AgonNote {
  AgonResultsNote(List<AgonResult> results, {this.askedAt})
    : results = List<AgonResult>.unmodifiable(results);

  final List<AgonResult> results;
  final DateTime? askedAt;
}

final class TaskAnswerNote extends AgonNote {
  const TaskAnswerNote({required this.taskTitle, required this.answer});

  final String taskTitle;
  final String answer;
}

String writeAgonNote(AgonNote note, {required DeviceId writtenOn}) {
  final JsonObject fields = switch (note) {
    AgonResultsNote() => <String, Object?>{
      _askedAtField: encodeOptionalMoment(note.askedAt),
      _resultsField: <JsonObject>[
        for (final AgonResult result in note.results) _encodeResult(result),
      ],
    },
    TaskAnswerNote() => <String, Object?>{
      _taskField: note.taskTitle,
      _answerField: note.answer,
    },
  };
  final JsonObject signedFields = <String, Object?>{
    ...fields,
    ...describeWritingDevice(writtenOn),
  };
  return '$_noteOpening${jsonEncode(signedFields)}';
}

AgonNote? readAgonNote(String message) {
  if (!message.startsWith(_noteOpening)) {
    return null;
  }

  try {
    return _decodeNote(message);
  } on FormatException {
    return null;
  }
}

AgonNote _decodeNote(String message) {
  final String noteText = readAttachedFiles(message).text;
  final JsonObject fields = decodeObject(
    jsonDecode(noteText.substring(_noteOpening.length)),
  );
  if (fields.containsKey(_resultsField)) {
    return AgonResultsNote(
      readListField(fields, _resultsField, _decodeResult),
      askedAt: readOptionalField(fields, _askedAtField, decodeMoment),
    );
  }
  return TaskAnswerNote(
    taskTitle: readField(fields, _taskField, decodeText),
    answer: readField(fields, _answerField, decodeText),
  );
}

JsonObject _encodeResult(AgonResult result) {
  final AgonItem? item = result.item;
  final String? problem = result.problem;
  return <String, Object?>{
    'command': result.command,
    if (item != null) 'item': encodeAgonItem(item),
    if (problem == null)
      'reply': _shortenReply(result.reply)
    else
      'problem': problem,
  };
}

AgonResult _decodeResult(Object? json) {
  final JsonObject fields = decodeObject(json);
  return AgonResult(
    command: readField(fields, 'command', decodeText),
    item: readOptionalField(fields, 'item', _decodeItem),
    reply: fields['reply'],
    problem: readOptionalField(fields, 'problem', decodeText),
  );
}

JsonObject encodeAgonItem(AgonItem item) {
  return <String, Object?>{
    'kind': item.kind.wireName,
    'id': item.id,
    'title': item.title,
  };
}

AgonItem _decodeItem(Object? json) {
  final JsonObject fields = decodeObject(json);
  return AgonItem(
    kind: readField(fields, 'kind', AgonItemKind.decode),
    id: readField(fields, 'id', decodeText),
    title: readField(fields, 'title', decodeText),
  );
}

Object? _shortenReply(Object? reply) {
  final Object? withoutLogs = _leaveOutLogs(reply);
  final String encodedReply = jsonEncode(withoutLogs);
  if (encodedReply.length <= _longestReply) {
    return withoutLogs;
  }
  return '${encodedReply.substring(0, _longestReply)}$_cutMark';
}

Object? _leaveOutLogs(Object? json) {
  if (json is List<Object?>) {
    return json.map(_leaveOutLogs).toList();
  }
  if (json is! Map<String, Object?>) {
    return json;
  }
  return <String, Object?>{
    for (final MapEntry<String, Object?> field in json.entries)
      if (field.key != 'log') field.key: _leaveOutLogs(field.value),
  };
}
