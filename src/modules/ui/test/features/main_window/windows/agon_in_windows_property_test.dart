import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_host.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/hosted_windows.dart';
import '../../../support/random_inputs.dart';
import '../../agents/talk_with_agon/support/shared_agon_chat.dart';

const int _windowIterations = 4;
const int _mostNewWindows = 3;
const int _mostRules = 3;

Future<void> _writeInWindow(WidgetTester tester, int windowIndex) async {
  final AgonHost host = tester.widget(find.byType(AgonHost).at(windowIndex));
  await host.session.sendUserMessage('go on', navigation: host.navigation);
  await pumpFrames(tester);
}

void main() {
  testWidgets('test_app_windows_host_property_all_windows_do_a_step_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747002);
    for (int i = 0; i < _windowIterations; i += 1) {
      final SharedAgonChat shared = SharedAgonChat();
      final HostedWindows hosted = await pumpWindowsOver(
        tester,
        shared.dependencies,
      );
      final int newWindowCount = 1 + random.nextInt(_mostNewWindows);
      for (int window = 0; window < newWindowCount; window += 1) {
        hosted.windowList.openSectionWindow();
      }
      await pumpFrames(tester);
      for (int window = newWindowCount; window >= 0; window -= 1) {
        shared.agon.keepWorking();
        await _writeInWindow(tester, window);
      }

      final int ruleCount = 1 + random.nextInt(_mostRules);
      await shared.answerWithNewRules(tester, ruleCount);

      expect(shared.newRuleCount, ruleCount);
      await tester.pumpWidget(const SizedBox.shrink());
    }
  });

  testWidgets('test_app_windows_host_property_a_closed_window_loses_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747003);
    for (int i = 0; i < _windowIterations; i += 1) {
      final SharedAgonChat shared = SharedAgonChat();
      final HostedWindows hosted = await pumpWindowsOver(
        tester,
        shared.dependencies,
      );
      hosted.windowList.openSectionWindow();
      await pumpFrames(tester);
      final int closedWindow = random.nextInt(2);
      shared.agon.keepWorking();
      await _writeInWindow(tester, closedWindow);
      hosted.nativeWindows.opened[closedWindow].closeByPerson();
      await pumpFrames(tester);

      final int ruleCount = 1 + random.nextInt(_mostRules);
      await shared.answerWithNewRules(tester, ruleCount);

      expect(shared.newRuleCount, ruleCount);
      await tester.pumpWidget(const SizedBox.shrink());
    }
  });
}
