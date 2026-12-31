import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter/widgets.dart';

enum RemovalChoice { keep, remove }

const String keepSubscriptionLabel = 'Keep';
const String removeSubscriptionLabel = 'Remove';
const String closeRemovalLabel = 'Close';
const String _firstLoginText =
    'Agon deletes its login and stops using it on this computer. Your own '
    'login outside Agon stays. Tasks that use it cannot run here until you '
    'add it again.';
const String _extraLoginText =
    'Its login and its own settings are deleted from this computer. '
    'Work that uses it waits until you choose another agent.';

String describeRemovalTitle(AgentSubscription subscription) {
  return 'Remove ${subscription.label}?';
}

String describeRemovalElsewhere(
  AgentSubscription subscription,
  String computers,
) {
  return '${subscription.label} runs on $computers. Open the app there and '
      'remove it in its Settings. If that computer is gone, remove it in '
      'Devices.';
}

String describeLeftLogin(AgentSubscription subscription) {
  return '${subscription.label} is removed, but it could not log out. Its '
      'login may stay valid for a while. To end it now, log out of that '
      'account on its website.';
}

class LeftLoginDialog extends StatelessWidget {
  const LeftLoginDialog({required this.subscription, super.key});

  final AgentSubscription subscription;

  @override
  Widget build(BuildContext context) {
    return AppDialog(
      title: '${subscription.label} is removed',
      content: <Widget>[Text(describeLeftLogin(subscription))],
      actions: <Widget>[
        AppButton.secondary(
          label: closeRemovalLabel,
          onPressed: () => Navigator.of(context).pop(),
        ),
      ],
    );
  }
}

class RemoveSubscriptionDialog extends StatelessWidget {
  const RemoveSubscriptionDialog({
    required this.subscription,
    required this.otherComputers,
    super.key,
  });

  final AgentSubscription subscription;
  final String? otherComputers;

  @override
  Widget build(BuildContext context) {
    final NavigatorState navigator = Navigator.of(context);
    final String? elsewhere = otherComputers;
    if (elsewhere != null) {
      return AppDialog(
        title: describeRemovalTitle(subscription),
        content: <Widget>[
          Text(describeRemovalElsewhere(subscription, elsewhere)),
        ],
        actions: <Widget>[
          AppButton.secondary(
            label: closeRemovalLabel,
            onPressed: () => navigator.pop(RemovalChoice.keep),
          ),
        ],
      );
    }

    return AppDialog(
      title: describeRemovalTitle(subscription),
      content: <Widget>[
        Text(subscription.isFirst ? _firstLoginText : _extraLoginText),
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
