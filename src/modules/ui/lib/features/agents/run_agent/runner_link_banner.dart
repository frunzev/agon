import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:flutter/widgets.dart';

String describeLostLink(String deviceName) {
  return 'This device cannot reach $deviceName';
}

String describeLinkNeed(String deviceName) {
  return 'Check the internet connection of this device and of $deviceName.';
}

class RunnerLinkBanner extends StatelessWidget {
  const RunnerLinkBanner({required this.deviceName, super.key});

  final String deviceName;

  @override
  Widget build(BuildContext context) {
    return NoticeBanner(
      tone: BannerTone.attention,
      icon: AppIconKind.alert,
      title: describeLostLink(deviceName),
      body: <Widget>[Text(describeLinkNeed(deviceName))],
    );
  }
}
