import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_workspaces.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/settings/workspace_settings_screen.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/forms/switch_field.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/random_inputs.dart';
import '../support/server_group_repositories.dart';
import 'settings/support/settings_screen_harness.dart';

const String _backupHint =
    'This computer keeps a live copy and takes over when the server is off.';
const List<String> _refusals = <String>[
  'the app server keeps no backups',
  'this device already keeps the app server',
  'could not reach the app server: down',
];

Future<void> _openSettings(
  WidgetTester tester,
  ScriptedServerBackupRepository repository,
) async {
  final AppDependencies dependencies = replaceRepositories(
    buildGalleryDependencies(),
    workspaceRepository: repository,
  );
  await pumpApp(
    tester,
    size: desktopSize,
    route: const SectionRoute(AppSection.settings),
    dependencies: dependencies,
  );
  await selectSettingsTab(tester, SettingsTab.server);
}

SwitchToggle _readToggle(WidgetTester tester) {
  return tester.widget<SwitchToggle>(findServerBackupToggle());
}

void main() {
  testWidgets('test_server_backup_toggle_property_refusal_is_shown', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9931);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String refusal = '${pickOne(random, _refusals)} $i';
      final FakeWorkspaceRepository inner = buildServerGroupRepository(
        galleryAppServerGroup,
      );
      final ScriptedServerBackupRepository repository =
          ScriptedServerBackupRepository(
            inner: inner,
            startBackup: () async => throw PeopleFacingRefusal(refusal),
          );
      await _openSettings(tester, repository);

      await tester.tap(findServerBackupToggle());
      await pumpFrames(tester);

      expect(find.text(refusal), findsOneWidget);
      expect(find.text(_backupHint), findsNothing);
      expect(_readToggle(tester).value, isFalse);
      expect(_readToggle(tester).onChanged, isNotNull);
      expect(tester.takeException(), isNull);
    }
  });
}
