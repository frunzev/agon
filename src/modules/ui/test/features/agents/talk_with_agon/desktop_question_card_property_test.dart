import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/desktop_question_card.dart';
import 'package:agent_orchestration/features/main_window/menu/problem_messenger.dart';
import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/windows/agon_popup_app.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/desktop/support/desktop_rig.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const int _mostPhrases = 400;
const Offset _farDown = Offset(0, -100000);

AppNavigation _openTasks() {
  return AppNavigation(initialRoute: const SectionRoute(AppSection.tasks));
}

Future<void> _pumpSmallestPopup(WidgetTester tester, DesktopRig rig) async {
  final AppDependencies dependencies = replaceRepositories(
    buildGalleryDependencies(),
    desktopGate: rig.gate,
  );
  useViewSize(tester, agonPopupShape.smallestSize);
  await tester.pumpWidget(const SizedBox.shrink());
  await tester.pumpWidget(
    AgonPopupApp(
      started: StartedApp(
        dependencies: dependencies,
        navigation: _openTasks(),
        runningNode: null,
      ),
      navigation: _openTasks(),
      onFullAppChosen: () {},
      onClosed: () {},
      messengerKey: MessengerKey(),
    ),
  );
}

void main() {
  testWidgets('test_desktop_question_card_property_any_text_can_be_read', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6801);
    final Rect popup = Offset.zero & agonPopupShape.smallestSize;

    for (int i = 0; i < widgetPropertyIterations * 3; i += 1) {
      final DesktopRig rig = await DesktopRig.openAllowed();
      await _pumpSmallestPopup(tester, rig);
      final String longText = List<String>.generate(
        random.nextInt(_mostPhrases),
        (_) => randomWordPhrase(random),
      ).join(' ');
      final DesktopQuestion question = DesktopQuestion(
        title: 'Send this?',
        detail: 'Type $longText',
        place: '',
      );
      unawaited(rig.control.ask(question));
      await pumpFrames(tester);

      expect(tester.takeException(), isNull);
      for (final String label in <String>[approveStepLabel, denyStepLabel]) {
        final Rect button = tester.getRect(find.text(label));
        expect(popup.expandToInclude(button), popup);
      }

      final Finder card = find.byType(DesktopQuestionCard);
      final Finder scrolled = find.descendant(
        of: card,
        matching: find.byType(SingleChildScrollView),
      );
      await tester.drag(scrolled, _farDown, warnIfMissed: false);
      await pumpFrames(tester);
      final Rect shownPart = tester.getRect(scrolled);
      final Rect detail = tester.getRect(
        find.descendant(of: card, matching: find.text(question.detail)),
      );
      expect(detail.bottom, lessThanOrEqualTo(shownPart.bottom + 1));

      rig.control.deny(question);
      await pumpFrames(tester);
    }
  });
}
