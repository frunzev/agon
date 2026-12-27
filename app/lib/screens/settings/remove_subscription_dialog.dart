import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/agent_subscription.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_dialog.dart';

enum RemovalChoice { keep, remove }

const String keepSubscriptionLabel = 'Keep';
const String removeSubscriptionLabel = 'Remove';

String describeRemovalTitle(AgentSubscription subscription) {
  return 'Remove ${subscription.label}?';
}

class RemoveSubscriptionDialog extends StatelessWidget {
  const RemoveSubscriptionDialog({required this.subscription, super.key});

  final AgentSubscription subscription;

  @override
  Widget build(BuildContext context) {
    final NavigatorState navigator = Navigator.of(context);

    return AppDialog(
      title: describeRemovalTitle(subscription),
      content: const <Widget>[
        Text(
          'Its login and its own settings are deleted from this computer. '
          'Work that uses it waits until you choose another agent.',
        ),
      ],
      actions: <Widget>[
        AppButton.secondary(
          label: keepSubscriptionLabel,
          onPressed: () => navigator.pop(RemovalChoice.keep),
        ),
        AppButton.danger(
          label: removeSubscriptionLabel,
          onPressed: () => navigator.pop(RemovalChoice.remove),
        ),
      ],
    );
  }
}
