import 'dart:async';

import 'package:agent_orchestration/features/agents/choose_agent/sandbox_dialogs.dart';
import 'package:agent_orchestration/features/agents/choose_agent/set_up_sandbox_button.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';

class SandboxSection extends StatefulWidget {
  const SandboxSection({
    required this.offers,
    required this.runnerRepository,
    super.key,
  });

  final List<PlaceOffer> offers;
  final RunnerRepository runnerRepository;

  @override
  State<SandboxSection> createState() => _SandboxSectionState();
}

class _SandboxSectionState extends State<SandboxSection> {
  bool _isChanging = false;

  @override
  Widget build(BuildContext context) {
    final bool isOff = isSandboxOff(widget.offers);
    final String? problem = findSandboxProblem(widget.offers);

    return PageSection(
      title: sandboxTitle,
      actions: <Widget>[
        Row(
          mainAxisSize: MainAxisSize.min,
          children: <Widget>[
            AppIconButton.quiet(
              label: sandboxQuestionLabel,
              icon: AppIconKind.question,
              onPressed: () => unawaited(_explain(context)),
            ),
            SwitchToggle(
              semanticLabel: sandboxTitle,
              value: !isOff,
              onChanged: _isChanging
                  ? null
                  : (bool isOn) => unawaited(_switch(context, isOn: isOn)),
            ),
          ],
        ),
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
            child: SetUpSandboxButton(
              runnerRepository: widget.runnerRepository,
            ),
          ),
        ],
      ],
    );
  }

  Future<void> _explain(BuildContext context) {
    return showAppDialog<void>(
      context: context,
      builder: (BuildContext _) => const SandboxHelpDialog(),
    );
  }

  Future<void> _switch(BuildContext context, {required bool isOn}) async {
    if (!isOn && !await _confirmDanger(context)) {
      return;
    }
    if (!context.mounted) {
      return;
    }

    setState(() => _isChanging = true);
    try {
      await runShowingRefusal(
        context: context,
        title: sandboxTitle,
        actionLabel: changeSettingLabel,
        action: isOn
            ? widget.runnerRepository.turnSandboxOn
            : widget.runnerRepository.turnSandboxOff,
      );
    } finally {
      if (mounted) {
        setState(() => _isChanging = false);
      }
    }
  }

  Future<bool> _confirmDanger(BuildContext context) async {
    final SandboxChoice? choice = await showAppDialog<SandboxChoice>(
      context: context,
      builder: (BuildContext _) => const TurnSandboxOffDialog(),
    );
    return choice == SandboxChoice.turnOff;
  }
}
