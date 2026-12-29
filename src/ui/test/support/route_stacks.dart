import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

void openRouteStack(AppNavigation navigation, List<AppRoute> routes) {
  navigation.openSection(routes.first);
  routes.skip(1).forEach(navigation.openRoute);
}
