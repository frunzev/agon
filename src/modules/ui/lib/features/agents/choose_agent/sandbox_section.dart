import 'package:agent_orchestration/features/agents/choose_agent/sandbox_controls.dart';
import 'package:agent_orchestration/features/agents/choose_agent/sandbox_dialogs.dart';
import 'package:agent_orchestration/features/agents/choose_agent/set_up_sandbox_button.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';

class SandboxSection extends StatelessWidget {
  const SandboxSection({
    required this.offers,
    required this.runnerRepository,
    super.key,
  });

  final List<PlaceOffer> offers;
  final RunnerRepository runnerRepository;

  @override
  Widget build(BuildContext context) {
    final bool isOff = isSandboxOff(offers);
    final String? problem = findSandboxProblem(offers);

    return PageSection(
      title: sandboxTitle,
      actions: <Widget>[
        SandboxControls(isOn: !isOff, runnerRepository: runnerRepository),
      ],
      children: <Widget>[
        if (isOff)
          const NoticeBanner(
            tone: BannerTone.danger,
            icon: AppIconKind.alert,
            title: sandboxOffTitle,
            body: <Widget>[SandboxDanger()],
          )
        else
          Text(sandboxOnText, style: context.textStyles.bodyMuted),
        if (problem != null) ...<Widget>[
          Text(problem),
          Align(
            alignment: Alignment.centerLeft,
            child: SetUpSandboxButton(runnerRepository: runnerRepository),
          ),
        ],
      ],
    );
  }
}
