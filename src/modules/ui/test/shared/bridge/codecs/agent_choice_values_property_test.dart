import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_chat_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/random_agent_choice_json.dart';
import '../support/random_run_json.dart';
import '../support/random_work_json.dart';

const List<String> _choiceFields = <String>['model', 'effort', 'choice'];

Map<String, Object?> _withoutChoice(Map<String, Object?> json) {
  return <String, Object?>{...json}
    ..removeWhere((String field, Object? _) => _choiceFields.contains(field));
}

void main() {
  test('test_encode_agent_choice_property_round_trips', () {
    final Random random = seededRandom(91031);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, Object?> choiceJson = randomAgentChoiceJson(random);

      expect(encodeAgentChoice(decodeAgentChoice(choiceJson)), choiceJson);
    }
  });

  test('test_decode_agent_choice_property_refuses_unknown_efforts', () {
    final Random random = seededRandom(91032);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, Object?> choiceJson = <String, Object?>{
        ...randomAgentChoiceJson(random),
        'effort': 'unknown ${randomText(random)}',
      };

      expect(() => decodeAgentChoice(choiceJson), throwsFormatException);
    }
  });

  test('test_write_choice_field_property_absent_choices_leave_no_trace', () {
    final Random random = seededRandom(91033);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, Object?> step = _withoutChoice(
        randomWorkflowAgentJson(random),
      );
      final Map<String, Object?> doer = _withoutChoice(
        randomTaskDoerJson(random),
      );
      final Map<String, Object?> message = _withoutChoice(
        randomChatMessageJson(random),
      );

      expect(encodeWorkflowAgent(decodeWorkflowAgent(step)), step);
      expect(encodeTaskDoer(decodeTaskDoer(doer)), doer);
      expect(encodeChatMessage(decodeChatMessage(message)), message);
    }
  });
}
