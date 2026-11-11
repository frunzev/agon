import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/screens/task_run/run_connection_notices.dart';
import 'package:agent_orchestration/widgets/notice_banner.dart';
import 'package:agent_orchestration/widgets/route_line.dart';

import '../../support/random_inputs.dart';
import 'support/random_panel_scenes.dart';

const String _runnerName = 'mac-studio';

List<Widget> _buildNotices(PanelScene scene) {
  return buildConnectionNotices(
    run: scene.run,
    shownStep: scene.shownStep,
    conversation: scene.conversation,
    runnerName: _runnerName,
    thisDevice: scene.thisDevice,
  );
}

bool _isRemoteActiveStep(PanelScene scene) {
  final DeviceId? runner = scene.shownStep.runner;
  final bool isRemote = runner != null && runner != scene.thisDevice.id;
  return isRemote && isRunActive(scene.run);
}

void main() {
  test('test_build_connection_notices_property_route_only_for_remote', () {
    final Random random = seededRandom(83101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PanelScene scene = randomPanelScene(random);

      final List<Widget> notices = _buildNotices(scene);

      final int routeCount = notices.whereType<RouteLine>().length;
      expect(routeCount, _isRemoteActiveStep(scene) ? 1 : 0);
    }
  });

  test('test_build_connection_notices_property_route_joins_you_to_agent', () {
    final Random random = seededRandom(83102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PanelScene scene = randomPanelScene(random);

      final List<RouteLine> routes = _buildNotices(scene)
          .whereType<RouteLine>()
          .toList();

      for (final RouteLine route in routes) {
        expect(route.startName, scene.thisDevice.name);
        expect(route.endName, _runnerName);
      }
    }
  });

  test('test_build_connection_notices_property_banner_only_after_loss', () {
    final Random random = seededRandom(83103);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PanelScene scene = randomPanelScene(random);

      final List<Widget> notices = _buildNotices(scene);

      final int bannerCount = notices.whereType<NoticeBanner>().length;
      final bool hasLostLink = scene.conversation.linkLostAt != null;
      expect(bannerCount, hasLostLink ? 1 : 0);
      expect(
        notices.length,
        bannerCount + (_isRemoteActiveStep(scene) ? 1 : 0),
      );
      if (notices.length == 2) {
        expect(notices.first, isA<RouteLine>());
        expect(notices.last, isA<NoticeBanner>());
      }
    }
  });
}
