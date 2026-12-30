import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/run_progress_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../../bridge/support/random_moments.dart';
import '../../../bridge/support/random_run_json.dart';
import 'support/live_run_views.dart';
import 'support/run_mapping_nodes.dart';

node.RunView _buildViewAround(
  Random random, {
  required node.Run run,
  required DateTime? linkLostAt,
}) {
  return node.RunView(
    run: run,
    progress: node.RunProgress.fromJson(randomRunProgressJson(random)),
    link: pickOne(random, node.RunnerLink.values),
    linkLostAt: linkLostAt,
  );
}

void main() {
  test('test_map_run_view_from_node_property_keeps_the_run_fields', () {
    final Random random = seededRandom(73303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = randomLiveRun(random);
      final node.RunView view = _buildViewAround(
        random,
        run: run,
        linkLostAt: randomOptionalMoment(random),
      );

      final Run mapped = mapRunViewFromNode(view);

      expect(describeRunBesidesLink(mapped), describeRunBesidesLink(run));
    }
  });

  test('test_map_run_view_from_node_property_link_loss_comes_from_view', () {
    final Random random = seededRandom(73304);

    for (int i = 0; i < propertyIterations; i += 1) {
      final node.Run run = node.decodeRun(randomRunJson(random));
      final DateTime? viewLinkLostAt = randomOptionalMoment(random);
      final node.RunView view = _buildViewAround(
        random,
        run: run,
        linkLostAt: viewLinkLostAt,
      );

      final Run mapped = mapRunViewFromNode(view);

      expect(mapped.linkLostAt, viewLinkLostAt);
      expect(mapped.link.name, view.link.name);
    }
  });
}
