import 'dart:math';

import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_page.dart';
import 'package:agent_orchestration/features/main_window/windows/open_app_window.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/recording_native_windows.dart';

const int _largestWindowCount = 6;

List<AppNavigation> _listSectionNavigations(AppWindowList windowList) {
  return <AppNavigation>[
    for (final OpenAppWindow window in windowList.windows)
      if (window.page case SectionWindowPage(:final AppNavigation navigation))
        navigation,
  ];
}

void main() {
  test('test_open_section_window_property_each_window_has_own_navigation', () {
    final Random random = seededRandom(4101);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AppWindowList windowList = AppWindowList(
        nativeWindows: RecordingNativeWindows(),
      );
      final int windowCount = 1 + random.nextInt(_largestWindowCount);
      for (int opened = 0; opened < windowCount; opened += 1) {
        windowList.openSectionWindow();
      }

      final List<AppNavigation> navigations = _listSectionNavigations(
        windowList,
      );
      expect(navigations.length, windowCount);
      expect(
        Set<AppNavigation>.identity()..addAll(navigations),
        hasLength(windowCount),
      );
      final AppNavigation moved = navigations[random.nextInt(windowCount)];
      moved.openRoute(const TaskRunRoute(RunId('run-moved')));
      for (final AppNavigation navigation in navigations) {
        final AppRoute expected = identical(navigation, moved)
            ? const TaskRunRoute(RunId('run-moved'))
            : const SectionRoute(AppSection.tasks);
        expect(navigation.currentRoute, expected);
      }
    }
  });

  test('test_open_agon_window_property_shows_agon_beside_the_run', () {
    final Random random = seededRandom(4111);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AppWindowList windowList = AppWindowList(
        nativeWindows: RecordingNativeWindows(),
      );
      final RunId runId = RunId('run-${random.nextInt(999)}');

      windowList.openAgonWindow(runId);

      final AppNavigation navigation = _listSectionNavigations(windowList)
          .single;
      expect(navigation.currentRoute, TaskRunRoute(runId));
      expect(navigation.isAgonOpen, isTrue);
    }
  });
}
