import 'package:agent_orchestration/features/devices/pair_device/route_line.dart';
import 'package:agent_orchestration/features/devices/pair_device/route_line_painter.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';

const String unknownLinkBadgeLabel = 'Encrypted';

RouteLine buildPairingLinkRoute({
  required String startName,
  required String endName,
  required RunnerLink? link,
}) {
  switch (link) {
    case null:
      return RouteLine(
        startName: startName,
        endName: endName,
        path: RoutePath.direct,
        badgeLabel: unknownLinkBadgeLabel,
        badgeIcon: AppIconKind.lock,
      );
    case RunnerLink.localNetwork:
      return RouteLine(
        startName: startName,
        endName: endName,
        path: RoutePath.direct,
        badgeLabel: 'Same network',
        badgeIcon: AppIconKind.lock,
      );
    case RunnerLink.otherNetwork:
      return RouteLine(
        startName: startName,
        endName: endName,
        path: RoutePath.direct,
        badgeLabel: 'Other network',
        badgeIcon: AppIconKind.lock,
      );
    case RunnerLink.unreachable:
      return RouteLine(
        startName: startName,
        endName: endName,
        path: RoutePath.broken,
        badgeLabel: 'Reconnecting',
        badgeIcon: AppIconKind.spinner,
      );
  }
}
