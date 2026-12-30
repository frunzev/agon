import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/menu/app_shell.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_page.dart';
import 'package:agent_orchestration/features/main_window/windows/open_app_window.dart';
import 'package:agent_orchestration/features/main_window/windows/run_window_screen.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_page_header.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_retry_button.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_run_screen.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/hosted_windows.dart';
import '../../../support/random_inputs.dart';

void main() {
  testWidgets('test_app_windows_host_property_windows_share_repositories', (
    WidgetTester tester,
  ) async {
    final HostedWindows hosted = await pumpHostedWindows(tester);
    hosted.windowList.openSectionWindow();
    await pumpFrames(tester);

    final List<AppShell> shells = tester
        .widgetList<AppShell>(find.byType(AppShell))
        .toList();
    expect(shells, hasLength(2));
    for (final AppShell shell in shells) {
      expect(shell.dependencies, same(hosted.dependencies));
    }
    expect(hosted.startCount, 1);
  });

  testWidgets('test_app_windows_host_property_each_window_navigates_alone', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(8101);
    final HostedWindows hosted = await pumpHostedWindows(tester);
    hosted.windowList.openSectionWindow();
    await pumpFrames(tester);
    final List<AppNavigation> navigations = listWindowNavigations(tester);
    final int movedIndex = random.nextInt(navigations.length);

    navigations[movedIndex].openRoute(
      const TaskRunRoute(GalleryRunIds.release42),
    );
    await pumpFrames(tester);

    expect(find.byType(TaskRunScreen), findsOneWidget);
    for (int index = 0; index < navigations.length; index += 1) {
      final AppRoute route = navigations[index].currentRoute;
      expect(route is TaskRunRoute, index == movedIndex);
    }
  });

  testWidgets('test_app_windows_host_property_windows_stay_in_sync', (
    WidgetTester tester,
  ) async {
    final HostedWindows hosted = await pumpHostedWindows(tester);
    hosted.windowList.openSectionWindow();
    await pumpFrames(tester);
    for (final AppNavigation navigation in listWindowNavigations(tester)) {
      navigation.openRoute(const TaskRunRoute(GalleryRunIds.release42));
    }
    await pumpFrames(tester);
    expect(find.byTooltip(stopAgentLabel), findsNWidgets(2));

    unawaited(
      hosted.dependencies.taskRepository.cancelRun(GalleryRunIds.release42),
    );
    await pumpFrames(tester);

    expect(find.byTooltip(stopAgentLabel), findsNothing);
    expect(find.text(retryRunLabel), findsNWidgets(2));
  });

  testWidgets('test_app_windows_host_property_closing_keeps_other_windows', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(8102);
    final HostedWindows hosted = await pumpHostedWindows(tester);
    hosted.windowList.openRunWindow(
      runId: GalleryRunIds.release42,
      title: 'release #42',
    );
    await pumpFrames(tester);
    expect(find.byType(RunWindowScreen), findsOneWidget);
    final int closedIndex = random.nextInt(2);

    hosted.nativeWindows.opened[closedIndex].closeByPerson();
    await pumpFrames(tester);

    final OpenAppWindow kept = hosted.windowList.windows.single;
    final bool keptRunWindow = kept.page is RunWindowPage;
    expect(keptRunWindow, closedIndex == 0);
    expect(
      find.byType(RunWindowScreen),
      keptRunWindow ? findsOneWidget : findsNothing,
    );
    expect(find.byType(AppShell), keptRunWindow ? findsNothing : findsOne);
    expect(tester.takeException(), isNull);
  });

  testWidgets('test_app_windows_host_property_run_page_opens_run_window', (
    WidgetTester tester,
  ) async {
    final HostedWindows hosted = await pumpHostedWindows(tester);
    listWindowNavigations(tester).single
        .openRoute(const TaskRunRoute(GalleryRunIds.release42));
    await pumpFrames(tester);

    await tester.tap(find.byTooltip(openInNewWindowLabel));
    await pumpFrames(tester);

    expect(hosted.windowList.windows.last.page, isA<RunWindowPage>());
    expect(find.byType(RunWindowScreen), findsOneWidget);
    expect(find.byType(TaskRunScreen), findsOneWidget);
    expect(
      listWindowNavigations(tester).single.currentRoute,
      const SectionRoute(AppSection.tasks),
    );
  });

  testWidgets('test_app_windows_host_property_agon_opens_beside_the_run', (
    WidgetTester tester,
  ) async {
    final HostedWindows hosted = await pumpHostedWindows(tester);
    hosted.windowList.openRunWindow(
      runId: GalleryRunIds.release42,
      title: 'release #42',
    );
    await pumpFrames(tester);

    tester
        .widget<RunWindowScreen>(find.byType(RunWindowScreen))
        .onAgonChosen();
    await pumpFrames(tester);

    final AppNavigation navigation = listWindowNavigations(tester).last;
    expect(hosted.windowList.windows.last.page, isA<SectionWindowPage>());
    expect(
      navigation.currentRoute,
      const TaskRunRoute(GalleryRunIds.release42),
    );
    expect(navigation.isAgonOpen, isTrue);
  });
}
