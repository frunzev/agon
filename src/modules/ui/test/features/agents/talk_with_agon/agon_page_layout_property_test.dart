import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_places.dart';
import 'package:agent_orchestration/shared/chat/suggestion_list.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/chat_composer_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';
import '../../../support/scripted_agon.dart';

const double _desktopWidth = 1280;
const double _smallestHeight = 640;
const int _heightRange = 300;
const String _longAnswer = 'I looked at everything you have.\n\n';
const int _answerRepeats = 30;

void main() {
  testWidgets('test_build_property_suggestions_keep_the_box_on_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90531);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Size size = Size(
        _desktopWidth,
        _smallestHeight + random.nextInt(_heightRange),
      );
      final ScriptedAgon agon = ScriptedAgon();
      final AppDependencies dependencies = agon.joinTo(
        buildGalleryDependencies(),
      );
      await tester.pumpWidget(const SizedBox.shrink());
      final AppNavigation navigation = await pumpApp(
        tester,
        size: size,
        route: const SectionRoute(AppSection.tasks),
        dependencies: dependencies,
      );
      agon.answerNext(_longAnswer * _answerRepeats);
      navigation.openAgon();
      await pumpFrames(tester);
      await tester.enterText(findComposerField(), 'what is there?');
      await tester.pump();
      await tester.tap(findSendButton());
      await pumpFrames(tester);

      await tester.enterText(findComposerField(), 'Retry @');
      await pumpFrames(tester);

      expect(find.byType(SuggestionList), findsOneWidget);
      expect(tester.takeException(), isNull, reason: '$size');
      expect(
        tester.getRect(find.byType(AgonMessageBox)).bottom,
        lessThan(size.height),
      );
    }
  }, variant: TargetPlatformVariant.only(TargetPlatform.macOS));

  testWidgets('test_agon_dock_property_the_page_ends_at_the_message_box', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90532);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: const SectionRoute(AppSection.tasks),
      );

      expect(
        tester.getRect(find.byType(AgonMessageBox)).top,
        moreOrLessEquals(tester.getRect(find.byType(AgonDock)).top),
        reason: 'width $width',
      );
    }
  });
}
