import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter/widgets.dart';

enum SandboxChoice { keepOn, turnOff }

class SandboxHelpDialog extends StatelessWidget {
  const SandboxHelpDialog({super.key});

  @override
  Widget build(BuildContext context) {
    return AppDialog(
      title: sandboxTitle,
      content: const <Widget>[Text(sandboxMeaningText), SandboxDanger()],
      actions: <Widget>[
        AppButton.secondary(
          label: closeSandboxHelpLabel,
          onPressed: () => Navigator.of(context).pop(),
        ),
      ],
    );
  }
}

class TurnSandboxOffDialog extends StatelessWidget {
  const TurnSandboxOffDialog({super.key});

  @override
  Widget build(BuildContext context) {
    final NavigatorState navigator = Navigator.of(context);
    return AppDialog(
      title: turnSandboxOffTitle,
      content: const <Widget>[SandboxDanger()],
      actions: <Widget>[
        AppButton.secondary(
          label: keepSandboxOnLabel,
          onPressed: () => navigator.pop(SandboxChoice.keepOn),
        ),
        AppButton.danger(
          label: turnSandboxOffLabel,
          onPressed: () => navigator.pop(SandboxChoice.turnOff),
        ),
      ],
    );
  }
}

class SandboxDanger extends StatelessWidget {
  const SandboxDanger({super.key});

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text(sandboxDangerTitle, style: context.textStyles.bodyBold),
        const Text(sandboxDangerText),
      ],
    );
  }
}
