import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _mostResults = 4;
const int _longestKeptReply = 20000;
const String _cutMark = '… (cut)';
const DeviceId _device = DeviceId('this-computer');

AgonResult _randomResult(Random random) {
  final bool isRefused = random.nextBool();
  final AgonItem item = AgonItem(
    kind: pickOne(random, AgonItemKind.values),
    id: randomText(random),
    title: randomText(random),
  );
  return AgonResult(
    command: randomText(random),
    item: random.nextBool() ? item : null,
    reply: isRefused ? null : <Object?>[randomText(random), random.nextInt(9)],
    problem: isRefused ? randomText(random) : null,
  );
}

Object? _describeResult(AgonResult result) {
  final AgonItem? item = result.item;
  return <Object?>[
    result.command,
    if (item != null) ...<Object?>[item.kind, item.id, item.title],
    result.reply,
    result.problem,
  ];
}

Object? _sendReply(Object? reply) {
  final AgonNote? note = readAgonNote(
    writeAgonNote(
      AgonResultsNote(<AgonResult>[
        AgonResult(
          command: 'show_run',
          item: null,
          reply: reply,
          problem: null,
        ),
      ]),
      writtenOn: _device,
    ),
  );
  return (note! as AgonResultsNote).results.single.reply;
}

void main() {
  test('test_write_agon_note_property_results_read_back', () {
    final Random random = seededRandom(90121);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<AgonResult> written = <AgonResult>[
        for (int j = 0; j < random.nextInt(_mostResults + 1); j += 1)
          _randomResult(random),
      ];
      final DateTime? askedAt = random.nextBool()
          ? randomUtcMoment(random)
          : null;
      final AgonNote? read = readAgonNote(
        writeAgonNote(
          AgonResultsNote(written, askedAt: askedAt),
          writtenOn: _device,
        ),
      );

      final AgonResultsNote readNote = read! as AgonResultsNote;
      expect(readNote.askedAt, askedAt);
      expect(
        readNote.results.map(_describeResult),
        written.map(_describeResult),
      );
    }
  });

  test('test_write_agon_note_property_task_answer_reads_back', () {
    final Random random = seededRandom(90122);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TaskAnswerNote written = TaskAnswerNote(
        taskTitle: randomText(random),
        answer: randomText(random),
      );
      final String message = writeAgonNote(written, writtenOn: _device);
      final TaskAnswerNote read = readAgonNote(message)! as TaskAnswerNote;

      expect(read.taskTitle, written.taskTitle);
      expect(read.answer, written.answer);
    }
  });

  test('test_read_agon_note_property_other_messages_are_no_note', () {
    final Random random = seededRandom(90123);

    for (int i = 0; i < propertyIterations; i += 1) {
      expect(readAgonNote(randomText(random)), isNull);
    }
  });

  test('test_write_agon_note_property_leaves_out_logs_at_any_depth', () {
    final Random random = seededRandom(90124);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, Object?> run = <String, Object?>{
        'id': randomText(random),
      };
      final Map<String, Object?> loggedRun = <String, Object?>{
        ...run,
        'log': randomText(random),
      };

      expect(
        _sendReply(<Object?>[
          <String, Object?>{'run': loggedRun},
        ]),
        <Object?>[
          <String, Object?>{'run': run},
        ],
      );
    }
  });

  test('test_write_agon_note_property_cuts_long_replies', () {
    final Random random = seededRandom(90125);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String longReply =
          'a' * (_longestKeptReply + random.nextInt(_longestKeptReply));
      final String sentReply = _sendReply(longReply)! as String;

      expect(sentReply, endsWith(_cutMark));
      expect(sentReply.length, _longestKeptReply + _cutMark.length);
    }
  });
}
