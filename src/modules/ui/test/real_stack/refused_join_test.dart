import 'package:agent_orchestration/features/devices/pair_device/join_words_panel.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/pairing_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/pairing_commands.dart'
    as node;
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/client_node_process.dart';
import 'support/real_stack.dart';
import 'support/runner_node_process.dart';
import 'support/stack_setup_forms.dart';
import 'support/stack_waiting.dart';

const String _hostName = 'studio-mac';
const String _refusedText = 'so this device was not paired';

void main() {
  testWidgets(
    'test_join_words_property_different_words_let_the_device_in_nowhere',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openForSetup(tester);
      final RunnerNodeProcess host = await askNode(
        tester,
        () => startClientNode(
          parentDirectory: stack.workingDirectory,
          deviceName: _hostName,
        ),
      );
      await askNode(
        tester,
        () => host.execute(
          const node.CreateHostedAccountCommand(
            workspaceName: homeWorkspaceName,
            deviceName: _hostName,
            role: node.DeviceRole.client,
          ),
        ),
      );
      final node.PairingRequestScreen session = await askNode(
        tester,
        () => host.execute(const node.StartPairingCommand()),
      );
      await tapWhenShown(tester, find.text('Client only'));
      await tapAndWait(
        tester,
        find.text('Continue'),
        expected: find.text('Enter the pairing code'),
      );
      await enterPairingCodeThroughSetup(
        tester,
        code: session.displayCode,
        submitLabel: 'Pair this Mac',
      );
      await waitUntilNodeAgrees(
        tester,
        description: 'the host to see the device that asks',
        check: () async {
          final node.PairingRequestScreen seen = await host.execute(
            node.PairingRequestCommand(code: session.code),
          );
          return seen.joining != null;
        },
      );
      await waitUntilShown(tester, find.text(wordsDifferLabel));

      await tapWhenShown(tester, find.text(wordsDifferLabel));

      await waitUntilGone(tester, find.text(wordsDifferLabel));
      await waitUntilShown(tester, find.textContaining(_refusedText));
      final node.StatusView status = await askNode(
        tester,
        () => stack.channel.execute(const node.StatusCommand()),
      );
      expect(status.account, isNull);
      final List<node.DeviceView> known = await askNode(
        tester,
        () => host.execute(const node.ListDevicesCommand()),
      );
      expect(known.single.device.name, _hostName);
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
    variant: TargetPlatformVariant.only(TargetPlatform.macOS),
  );
}
