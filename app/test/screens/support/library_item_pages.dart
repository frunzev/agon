import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';

Future<AppNavigation> pumpDesktopSection(
  WidgetTester tester, {
  required AppDependencies dependencies,
  required AppSection section,
}) {
  return pumpApp(
    tester,
    size: desktopSize,
    route: SectionRoute(section),
    dependencies: dependencies,
  );
}

typedef GalleryDesktopSection = ({
  AppDependencies dependencies,
  AppNavigation navigation,
});

Future<GalleryDesktopSection> openGalleryDesktopSection(
  WidgetTester tester,
  AppSection section,
) async {
  final AppDependencies dependencies = buildGalleryDependencies();
  final AppNavigation navigation = await pumpDesktopSection(
    tester,
    dependencies: dependencies,
    section: section,
  );
  return (dependencies: dependencies, navigation: navigation);
}
