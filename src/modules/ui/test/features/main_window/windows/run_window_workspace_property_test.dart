import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/node_backed/support/run_in_one_workspace.dart';
import '../../../support/node_run_window.dart';
import '../../../support/random_inputs.dart';

const int _windowIterations = 4;
const String _deletedTitle = 'This run was deleted';
const String _otherWorkspaceTitle = 'This run is in another workspace';

void main() {
  testWidgets('test_run_window_screen_property_waits_for_its_workspace', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6311);
    for (int i = 0; i < _windowIterations; i += 1) {
      final RunInOneWorkspace started = await openNodeRunWindow(
        tester,
        random,
      );

      await openWorkspaceInAnotherWindow(
        tester,
        started.rig,
        started.otherWorkspaceId,
      );
      expect(tester.takeException(), isNull);
      expect(find.text(_otherWorkspaceTitle), findsOneWidget);
      expect(find.text(_deletedTitle), findsNothing);

      await openWorkspaceInAnotherWindow(
        tester,
        started.rig,
        started.workspaceId,
      );
      expect(tester.takeException(), isNull);
      expect(find.text(started.task.title), findsOneWidget);
      await closeNodeRunWindow(tester, started.rig);
    }
  });

  testWidgets('test_run_window_screen_property_deleted_elsewhere_says_so', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6312);
    for (int i = 0; i < _windowIterations; i += 1) {
      final RunInOneWorkspace started = await openNodeRunWindow(
        tester,
        random,
      );

      await deleteTaskOnAnotherDevice(tester, started);

      expect(tester.takeException(), isNull);
      expect(find.text(_deletedTitle), findsOneWidget);
      await closeNodeRunWindow(tester, started.rig);
    }
  });
}
