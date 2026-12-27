import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/widgets/notice_banner.dart';

const String networksCannotConnectTitle = 'These two networks cannot connect';

String describeSameNetworkNeed(String deviceName) {
  return 'This device and $deviceName connect when both are on the same '
      'network.';
}

class RunnerLinkBanner extends StatelessWidget {
  const RunnerLinkBanner({required this.deviceName, super.key});

  final String deviceName;

  @override
  Widget build(BuildContext context) {
    return NoticeBanner(
      tone: BannerTone.attention,
      icon: AppIconKind.alert,
      title: networksCannotConnectTitle,
      body: <Widget>[Text(describeSameNetworkNeed(deviceName))],
    );
  }
}
