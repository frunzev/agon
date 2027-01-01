part of 'app_route.dart';

sealed class SetupRoute extends AppRoute {
  const SetupRoute() : super(AppSection.devices);
}

final class SetupRoleRoute extends SetupRoute {
  const SetupRoleRoute();
}

final class PairingCodeEntryRoute extends SetupRoute {
  const PairingCodeEntryRoute(this.role, {this.continuesSavedJoin = false});

  final DeviceRole role;
  final bool continuesSavedJoin;

  @override
  String get identity =>
      continuesSavedJoin ? '${role.name} continued' : role.name;
}

final class PairingDoneRoute extends SetupRoute {
  const PairingDoneRoute(this.outcome);

  final PairingOutcome outcome;

  @override
  String get identity => outcome.deviceName;
}
