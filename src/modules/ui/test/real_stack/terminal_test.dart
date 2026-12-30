import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/features/tasks/use_terminal/terminal_body.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_field.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_offer.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_panel.dart';
import 'package:agent_orchestration/features/workspaces/choose_devices/slots_indicator.dart';
import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/computer_permission_commands.dart';
import 'package:agent_orchestration/shared/data/models/computer_permission.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import '../support/workspace_device_finders.dart';
import 'support/real_stack.dart';
import 'support/runner_device.dart';
import 'support/stack_navigation.dart';
import 'support/stack_node_reads.dart';
import 'support/stack_pairing.dart';
import 'support/stack_waiting.dart';

const String _notAllowed =
    "that computer's settings let no other device open a terminal";
const int _commandCount = 3;
const int _largestNumber = 100000;

Finder _findInTerminal(String text) {
  return find.descendant(
    of: find.byType(TerminalBody),
    matching: find.textContaining(text, findRichText: true),
  );
}

Future<bool> _isRunnerOnline(RealStack stack) async {
  final node.RunnerView? runner = await findNodeRunner(
    stack: stack,
    deviceName: runnerDeviceName,
  );
  return runner?.runner.online ?? false;
}

bool _isTerminalOpen(WidgetTester tester) {
  final Finder body = find.byType(TerminalBody);
  return body.evaluate().isNotEmpty &&
      (tester.widget<TerminalBody>(body).session.terminal?.isOpen ?? false);
}

Future<void> _allowTerminals(
  WidgetTester tester, {
  required RunnerDevice runner,
  required bool isAllowed,
}) {
  return askNode(
    tester,
    () => runner.node.execute(
      ChooseComputerPermissionCommand(
        permission: ComputerPermission.openTerminals,
        isAllowed: isAllowed,
      ),
    ),
  );
}

Future<void> _runInTerminal(WidgetTester tester, String command) async {
  await tester.tap(find.byType(TerminalBody));
  await tester.pump();
  tester.testTextInput.enterText('$erasableMark$command');
  await tester.sendKeyEvent(LogicalKeyboardKey.enter);
}

void main() {
  testWidgets(
    'test_terminal_property_works_only_while_that_computer_allows_it',
    (WidgetTester tester) async {
      final Random random = seededRandom(8110);
      final RealStack stack = await RealStack.openWithAccount(tester);
      final RunnerDevice runner = await startPairedRunner(
        tester,
        stack: stack,
      );
      await waitUntilNodeAgrees(
        tester,
        description: 'the paired runner online',
        check: () => _isRunnerOnline(stack),
      );
      await openDevices(tester);
      await waitUntilShown(tester, find.byType(SlotsIndicator));
      await tapAndWait(
        tester,
        findWorkspaceDevice(
          workspaceName: homeWorkspaceName,
          deviceName: runnerDeviceName,
        ),
        expected: findPageTitle(runnerDeviceName),
      );
      await tapAndWait(
        tester,
        find.text(openTerminalLabel),
        expected: _findInTerminal(_notAllowed),
      );
      expect(_isTerminalOpen(tester), isFalse);

      await _allowTerminals(tester, runner: runner, isAllowed: true);
      await tapAndWait(
        tester,
        find.byTooltip(closeTerminalLabel),
        expected: find.text(openTerminalLabel),
      );
      await tapWhenShown(tester, find.text(openTerminalLabel));
      await waitUntilTrue(
        tester,
        description: 'the terminal to open',
        isReached: () => _isTerminalOpen(tester),
      );
      final Directory home = Directory(
        '${stack.workingDirectory.path}/$runnerDeviceName/home',
      );
      for (int i = 0; i < _commandCount; i += 1) {
        final int first = random.nextInt(_largestNumber);
        final int second = random.nextInt(_largestNumber);
        final String traceName = 'trace-$i';
        await _runInTerminal(
          tester,
          'expr $first + $second | tee "\$HOME/$traceName"',
        );
        final String sum = '${first + second}';
        await waitUntilShown(tester, _findInTerminal(sum));
        expect(File('${home.path}/$traceName').readAsStringSync().trim(), sum);
      }

      await _allowTerminals(tester, runner: runner, isAllowed: false);
      await waitUntilTrue(
        tester,
        description: 'the terminal to close',
        isReached: () => !_isTerminalOpen(tester),
      );
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );
}
