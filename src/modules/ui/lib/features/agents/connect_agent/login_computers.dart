import 'package:agent_orchestration/features/agents/shared/agent_login_places.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';

const String thisComputerText = 'This computer';
const String onlineComputerText = 'Online';

final class LoginComputer {
  const LoginComputer({
    required this.deviceId,
    required this.name,
    required this.standing,
    required this.loginPlace,
    required this.elsewhereHint,
  });

  final DeviceId deviceId;
  final String name;
  final String standing;
  final AgentPlace? loginPlace;
  final String? elsewhereHint;
}

List<LoginComputer> listLoginComputers({
  required AgentSubscription subscription,
  required List<Runner> runners,
  required DeviceNames deviceNames,
  required DeviceId thisDeviceId,
  required List<PlaceOffer>? thisDeviceOffers,
}) {
  return <LoginComputer>[
    if (thisDeviceOffers != null)
      _describeThisComputer(
        subscription: subscription,
        deviceId: thisDeviceId,
        name: deviceNames.describeDevice(thisDeviceId),
        offers: thisDeviceOffers,
      ),
    for (final Runner runner in runners)
      if (runner.online && runner.deviceId != thisDeviceId)
        _describeOtherComputer(
          subscription: subscription,
          deviceId: runner.deviceId,
          name: deviceNames.describeDevice(runner.deviceId),
        ),
  ];
}

LoginComputer _describeThisComputer({
  required AgentSubscription subscription,
  required DeviceId deviceId,
  required String name,
  required List<PlaceOffer> offers,
}) {
  final AgentPlace? loginPlace = findLoginPlace(subscription, offers);
  return LoginComputer(
    deviceId: deviceId,
    name: name,
    standing: thisComputerText,
    loginPlace: loginPlace,
    elsewhereHint: loginPlace == null
        ? '${subscription.label} logs in only when agents run on this '
              "computer without Docker. Turn that on on this computer's page "
              'in Devices.'
        : null,
  );
}

LoginComputer _describeOtherComputer({
  required AgentSubscription subscription,
  required DeviceId deviceId,
  required String name,
}) {
  return LoginComputer(
    deviceId: deviceId,
    name: name,
    standing: onlineComputerText,
    loginPlace: null,
    elsewhereHint:
        'The login is done on $name. Open the app there and add '
        '${subscription.label} in its Settings.',
  );
}
