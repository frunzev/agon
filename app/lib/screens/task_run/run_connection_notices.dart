import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/time_phrases.dart';
import 'package:agent_orchestration/screens/shared/runner_link_route.dart';
import 'package:agent_orchestration/widgets/notice_banner.dart';

bool _showsRunnerLink({
  required Run run,
  required RunStep shownStep,
  required Device thisDevice,
}) {
  final DeviceId? stepRunner = shownStep.runner;
  if (stepRunner == null || stepRunner == thisDevice.id) {
    return false;
  }
  return isRunActive(run);
}

Widget _buildLostLinkBanner(DateTime linkLostAt) {
  return NoticeBanner(
    tone: BannerTone.attention,
    icon: AppIconKind.alert,
    title: 'Lost the direct link at ${formatClockTime(linkLostAt)}',
    body: const <Widget>[
      Text(
        'Trying the relay now. The agent keeps working in its sandbox, '
        'and your messages wait here until it is back.',
      ),
    ],
  );
}

List<Widget> buildConnectionNotices({
  required Run run,
  required RunStep shownStep,
  required Conversation conversation,
  required String runnerName,
  required Device thisDevice,
}) {
  final DateTime? linkLostAt = conversation.linkLostAt;
  final bool showsRunnerLink = _showsRunnerLink(
    run: run,
    shownStep: shownStep,
    thisDevice: thisDevice,
  );

  return <Widget>[
    if (showsRunnerLink)
      buildRunnerLinkRoute(
        startName: thisDevice.name,
        endName: runnerName,
        link: conversation.link,
      ),
    if (linkLostAt != null) _buildLostLinkBanner(linkLostAt),
  ];
}
