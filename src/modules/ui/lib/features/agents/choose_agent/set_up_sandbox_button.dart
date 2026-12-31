import 'dart:async';

import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/widgets.dart';

const String settingUpSandboxLabel = 'Setting up the sandbox';

class SetUpSandboxButton extends StatefulWidget {
  const SetUpSandboxButton({required this.runnerRepository, super.key});

  final RunnerRepository runnerRepository;

  @override
  State<SetUpSandboxButton> createState() => _SetUpSandboxButtonState();
}

class _SetUpSandboxButtonState extends State<SetUpSandboxButton> {
  bool _isSettingUp = false;

  @override
  Widget build(BuildContext context) {
    return AppButton.secondary(
      label: _isSettingUp ? settingUpSandboxLabel : setUpSandboxLabel,
      onPressed: _isSettingUp ? null : () => unawaited(_setUp(context)),
    );
  }

  Future<void> _setUp(BuildContext context) async {
    setState(() => _isSettingUp = true);
    try {
      await runShowingRefusal(
        context: context,
        title: sandboxTitle,
        actionLabel: setUpSandboxLabel,
        action: widget.runnerRepository.buildRunnerImage,
      );
    } finally {
      if (mounted) {
        setState(() => _isSettingUp = false);
      }
    }
  }
}
