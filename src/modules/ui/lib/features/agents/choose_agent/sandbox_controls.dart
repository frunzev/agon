import 'dart:async';

import 'package:agent_orchestration/features/agents/choose_agent/sandbox_dialogs.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:flutter/widgets.dart';

class SandboxControls extends StatefulWidget {
  const SandboxControls({
    required this.isOn,
    required this.runnerRepository,
    super.key,
  });

  final bool isOn;
  final RunnerRepository runnerRepository;

  @override
  State<SandboxControls> createState() => _SandboxControlsState();
}

class _SandboxControlsState extends State<SandboxControls> {
  bool _isChanging = false;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        AppIconButton.quiet(
          label: sandboxQuestionLabel,
          icon: AppIconKind.question,
          onPressed: () => unawaited(_explain(context)),
        ),
        SwitchToggle(
          semanticLabel: sandboxTitle,
          value: widget.isOn,
          onChanged: _isChanging
              ? null
              : (bool isOn) => unawaited(_switch(context, isOn: isOn)),
        ),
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
