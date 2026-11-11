import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/tool_activity_values.dart'
    as node;
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/data/node_backed/mapping/tool_activity_mapping.dart';

import '../../../bridge/support/random_run_json.dart';
import '../../../support/random_inputs.dart';
import '../../models/support/random_tool_activities.dart';

node.ToolActivity _decodeRandomNodeActivity(Random random) {
  if (random.nextBool()) {
    return node.ToolCall.fromJson(randomToolCallJson(random));
  }
  return node.ToolOutput.fromJson(randomToolOutputJson(random));
}

void main() {
  test('test_map_tool_activity_from_node_property_round_trips_hostile', () {
    final Random random = seededRandom(74001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolActivity? activity = randomToolActivity(random);

      final ToolActivity? mapped = mapToolActivityFromNode(
        buildNodeToolActivity(activity),
      );

      expect(describeToolActivity(mapped), describeToolActivity(activity));
    }
  });

  test('test_map_tool_activity_from_node_property_keeps_the_kind', () {
    final Random random = seededRandom(74002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final node.ToolActivity wire = _decodeRandomNodeActivity(random);

      final ToolActivity? mapped = mapToolActivityFromNode(wire);

      expect(mapped, isNotNull);
      expect(wire is node.ToolCall, mapped is ToolCall);
      expect(wire is node.ToolOutput, mapped is ToolOutput);
    }
  });

  test('test_map_tool_activity_from_node_property_commutes_with_json', () {
    final Random random = seededRandom(74003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final node.ToolActivity wire = _decodeRandomNodeActivity(random);
      final node.ToolActivity? reread = node.readToolActivity(
        node.writeToolActivity(wire),
      );

      expect(
        describeToolActivity(mapToolActivityFromNode(reread)),
        describeToolActivity(mapToolActivityFromNode(wire)),
      );
    }
  });

  test('test_map_tool_activity_from_node_property_file_changes_are_fixed', () {
    final Random random = seededRandom(74004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolCall call = randomToolCall(random, callId: randomText(random));

      final ToolActivity? mapped = mapToolActivityFromNode(
        buildNodeToolActivity(call),
      );

      final ToolCall mappedCall = mapped! as ToolCall;
      expect(mappedCall.fileChanges.length, call.fileChanges.length);
      expect(
        () => mappedCall.fileChanges.add(randomFileChange(random)),
        throwsUnsupportedError,
      );
    }
  });

  test('test_map_tool_activity_from_node_nothing_maps_to_null', () {
    expect(mapToolActivityFromNode(null), isNull);
  });
}
