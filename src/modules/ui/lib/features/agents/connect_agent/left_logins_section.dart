import 'dart:async';

import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';

const String leftLoginsTitle = 'Logins left outside the sandbox';
const String leftLoginsText =
    'These logins are from before the sandbox. No agent uses them now. '
    'Delete them, so nothing of your agents stays on this computer.';

String describeDeletingLeftLogin(AgentSubscription subscription) {
  return 'Delete ${subscription.label}';
}

class LeftLoginsSection extends StatelessWidget {
  const LeftLoginsSection({
    required this.leftLogins,
    required this.repository,
    super.key,
  });

  final List<RunnerAgent> leftLogins;
  final AgentLoginRepository repository;

  @override
  Widget build(BuildContext context) {
    return PageSection(
      title: leftLoginsTitle,
      children: <Widget>[
        Text(leftLoginsText, style: context.textStyles.bodyMuted),
        Wrap(
          spacing: AppSpacing.space2,
          runSpacing: AppSpacing.space2,
          children: <Widget>[
            for (final RunnerAgent left in leftLogins)
              AppButton.danger(
                label: describeDeletingLeftLogin(left.subscription),
                onPressed: () => unawaited(_delete(context, left)),
              ),
          ],
        ),
      ],
    );
  }

  Future<void> _delete(BuildContext context, RunnerAgent left) {
    return runShowingRefusal(
      context: context,
      title: leftLoginsTitle,
      actionLabel: describeDeletingLeftLogin(left.subscription),
      action: () => repository.removeSubscription(
        left.subscription,
        left.place,
      ),
    );
  }
}
