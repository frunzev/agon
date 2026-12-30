import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';

List<AppRoute> keepRunnerStatusAtRoot({
  required List<AppRoute> routes,
  required DeviceId deviceId,
  required DeviceRole role,
}) {
  if (!roleShowsOnlyRunnerStatus(role)) {
    return routes;
  }
  final AppRoute runnerStatusRoute = RunnerDetailRoute(deviceId);
  return <AppRoute>[runnerStatusRoute, ...routes.skip(1)];
}
