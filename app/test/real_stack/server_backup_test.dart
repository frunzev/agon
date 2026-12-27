import 'package:agent_orchestration/bridge/commands/account_commands.dart'
    as node;
import 'package:agent_orchestration/screens/settings.dart';
import 'package:agent_orchestration/widgets/forms/switch_field.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/client_node_process.dart';
import 'support/real_stack.dart';
import 'support/runner_node_process.dart';
import 'support/stack_settings.dart';
import 'support/stack_waiting.dart';

const String _backupDeviceName = 'studio-mac';
const String _activeText = 'This device · Active server';
const String _backupText = 'Backup · Up to date';

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_start_server_backup_property_settings_show_the_backup_device',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithHostedAccount(tester);
      final RunnerNodeProcess backupNode = await askNode(
        tester,
        () => startClientNode(
          parentDirectory: stack.workingDirectory,
          deviceName: _backupDeviceName,
        ),
      );
      await askNode(
        tester,
        () => pairClientDevice(
          askHost: stack.channel.execute,
          askJoining: backupNode.execute,
          joiningName: _backupDeviceName,
          workspaceId: stack.homeWorkspaceId,
        ),
      );
      await askNode(
        tester,
        () => backupNode.execute(const node.StartServerBackupCommand()),
      );

      await openSettingsTab(
        tester,
        tabLabel: 'Server',
        expected: find.text('App server'),
      );
      await waitUntilShown(tester, find.text(_backupDeviceName));
      await waitUntilShown(tester, find.text(_backupText));

      expect(find.text(_activeText), findsOneWidget);
      final SwitchToggle toggle = tester.widget<SwitchToggle>(
        find.byWidgetPredicate(
          (Widget widget) =>
              widget is SwitchToggle &&
              widget.semanticLabel != connectAcrossNetworksLabel,
        ),
      );
      expect(toggle.value, isTrue);
      expect(toggle.onChanged, isNotNull);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
