import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/lists/item_action.dart';

const String openItemLabel = 'Open';
ItemAction buildRouteAction({
  required String label,
  required AppNavigation navigation,
  required AppRoute route,
}) {
  return ItemAction(
    label: label,
    onSelected: () => navigation.openRoute(route),
  );
}
