import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:flutter/widgets.dart';

class RunnerProblemBanner extends StatelessWidget {
  const RunnerProblemBanner({
    required this.problem,
    required this.repair,
    super.key,
  });

  final String problem;
  final Widget? repair;

  @override
  Widget build(BuildContext context) {
    return NoticeBanner(
      tone: BannerTone.attention,
      icon: AppIconKind.alert,
      title: runnerProblemTitle,
      body: <Widget>[Text(problem)],
      actions: <Widget>[?repair],
    );
  }
}
