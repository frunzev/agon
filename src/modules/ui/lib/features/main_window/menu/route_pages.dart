import 'package:agent_orchestration/features/main_window/menu/deleted_record_guard.dart';
import 'package:agent_orchestration/features/main_window/menu/rising_page.dart';
import 'package:agent_orchestration/features/main_window/windows/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';

List<Page<Object?>> buildRoutePages({
  required List<AppRoute> routes,
  required AppDependencies dependencies,
  required AppNavigation navigation,
  required RunWindowOpener? runWindowOpener,
}) {
  final List<Page<Object?>> pages = <Page<Object?>>[];

  for (int index = 0; index < routes.length; index += 1) {
    final AppRoute route = routes[index];
    pages.add(
      RisingPage(
        key: ValueKey<(int, LocalKey)>((index, route.pageKey)),
        child: DeletedRecordGuard(
          route: route,
          dependencies: dependencies,
          navigation: navigation,
          runWindowOpener: runWindowOpener,
        ),
      ),
    );
  }

  return pages;
}
