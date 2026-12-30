import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:flutter/widgets.dart';

class RunnerProblemBanner extends StatelessWidget {
  const RunnerProblemBanner({
    required this.problem,
    required this.onRunLocally,
    super.key,
  });

  final String problem;
  final VoidCallback? onRunLocally;

  @override
  Widget build(BuildContext context) {
    final VoidCallback? runLocally = onRunLocally;

    return NoticeBanner(
      tone: BannerTone.attention,
      icon: AppIconKind.alert,
      title: runnerProblemTitle,
      body: <Widget>[Text(problem)],
      actions: <Widget>[
        if (runLocally != null)
          AppButton.secondary(label: runLocallyLabel, onPressed: runLocally),
      ],
    );
  }
}
