import 'dart:math';

import 'package:agent_orchestration/presentation/host_text.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/joined_text_segments.dart';
import '../support/random_inputs.dart';
import '../support/sample_scopes.dart';

void main() {
  test('test_segment_host_names_property_rejoins_to_the_input', () {
    final Random random = seededRandom(4101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String text =
          '${randomWordPhrase(random)} huggingface.co '
          '${randomText(random)}';
      final List<TextSegment> segments = segmentHostNames(text);

      expect(joinSegmentTexts(segments), text);
      expect(
        segments.any(
          (TextSegment s) =>
              s.face == TextFace.monospace && s.text == 'huggingface.co',
        ),
        isTrue,
      );
    }
  });

  test('test_describe_reachable_hosts_property_every_host_in_monospace', () {
    final Random random = seededRandom(4102);
    const List<String> hosts = <String>[
      'api.anthropic.com',
      'github.com',
      'gitlab.com',
      'huggingface.co',
    ];

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> chosen = pickSome(random, hosts);
      final List<TextSegment> segments = describeReachableHosts(chosen);
      final List<String> monospaced = <String>[
        for (final TextSegment segment in segments)
          if (segment.face == TextFace.monospace) segment.text,
      ];

      expect(monospaced, chosen);
    }
    expect(
      joinSegmentTexts(
        describeReachableHosts(const <String>[
          'api.anthropic.com',
          'github.com',
        ]),
      ),
      'api.anthropic.com through the hub, github.com read-only',
    );
  });

  test('test_describe_container_network_property_names_hosts_then_stops', () {
    final Random random = seededRandom(4103);
    const List<String> hosts = <String>['api.anthropic.com', 'github.com'];

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> chosen = pickSome(random, hosts);
      final String described = joinSegmentTexts(
        describeContainerNetwork(chosen),
      );

      final String reachable = joinSegmentTexts(
        describeReachableHosts(chosen),
      );
      final String expected = chosen.isEmpty
          ? 'Nothing.'
          : '$reachable. Nothing else.';
      expect(described, expected);
    }
  });
}
