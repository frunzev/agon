import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';

import '../../support/app_harness.dart';
import '../../support/form_finders.dart';

const String _deleteLabel = 'Delete';
const String _cannotUndoNotice = "This can't be undone.";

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

Future<AppNavigation> openRouteOverDesktopSection(
  WidgetTester tester, {
  required AppDependencies dependencies,
  required AppSection section,
  required AppRoute route,
}) async {
  final AppNavigation navigation = await pumpDesktopSection(
    tester,
    dependencies: dependencies,
    section: section,
  );
  navigation.openRoute(route);
  await pumpFrames(tester);
  return navigation;
}

Future<AppNavigation> openRouteOverRunnerPage(
  WidgetTester tester, {
  required AppDependencies dependencies,
  required AppRoute route,
}) async {
  final AppNavigation navigation = await pumpApp(
    tester,
    size: desktopSize,
    route: const RunnerDetailRoute(GalleryDeviceIds.gpuBox),
    dependencies: dependencies,
  );
  navigation.replaceRoute(route);
  await pumpFrames(tester);
  return navigation;
}

Future<void> confirmShownDeletion(
  WidgetTester tester, {
  required String confirmLabel,
}) async {
  await tapVisible(tester, find.text(_deleteLabel));
  await pumpFrames(tester);
  await tapVisible(tester, find.text(confirmLabel));
  await pumpFrames(tester);
}

Future<void> keepAfterDeletionQuestion(
  WidgetTester tester, {
  required String question,
  required String explanation,
  required String keepLabel,
}) async {
  await tapVisible(tester, find.text(_deleteLabel));
  await pumpFrames(tester);
  expect(find.text(question), findsOne);
  expect(find.text(explanation), findsOne);
  expect(find.text(_cannotUndoNotice), findsOne);
  await tapVisible(tester, find.text(keepLabel));
  await pumpFrames(tester);
}
