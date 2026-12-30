import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_interruption.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _mostCommands = 9;
const String _command = 'create_task';
const AgonResult _done = AgonResult(
  command: _command,
  item: null,
  reply: null,
  problem: null,
);
const AgonResult _refused = AgonResult.withProblem(
  command: _command,
  problem: 'The project 7 does not exist',
);
final RegExp _number = RegExp(r'\d+');

void main() {
  test('test_describe_interruptions_property_one_line_with_the_number', () {
    final Random random = seededRandom(2747301);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<AgonInterruption, int> commandCounts = <AgonInterruption, int>{
        for (final AgonInterruption interruption in AgonInterruption.values)
          if (random.nextBool())
            interruption: 1 + random.nextInt(_mostCommands),
      };
      final List<AgonResult> results = <AgonResult>[
        _done,
        _refused,
        for (final AgonInterruption interruption in commandCounts.keys)
          ...List<AgonResult>.filled(
            commandCounts[interruption]!,
            AgonResult.withProblem(
              command: _command,
              problem: interruption.problem,
            ),
          ),
      ]..shuffle(random);

      final List<String> lines = describeInterruptions(results);

      expect(<int>[
        for (final String line in lines)
          int.parse(_number.firstMatch(line)!.group(0)!),
      ], commandCounts.values);
      expect(lines.toSet(), hasLength(lines.length));
    }
  });

  test('test_is_interruption_property_other_problems_stay_visible', () {
    final Random random = seededRandom(2747302);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonInterruption interruption = pickOne(
        random,
        AgonInterruption.values,
      );

      expect(isInterruption(interruption.problem), isTrue);
      expect(isInterruption(randomText(random)), isFalse);
    }
  });
}
