import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_chat_view.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_frame.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_host.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_place_select.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_places.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_placement.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';
import '../../../support/widget_harness.dart';

const double _headerGap = 4;
const double _chatGap = 12;
const double _agonIconExtent = 20;
const double _introductionPadding = 8;
const double _introductionGap = 32;
const double _popupPadding = 12;
const double _phoneHeightShare = 0.6;
const double _desktopHeightShare = 0.7;
const double _smallestHeight = 700;
const double _largestHeight = 1100;
const double _tolerance = 1;
const int _manyWords = 4000;

Finder _findInFrame(Finder matching) {
  return find.descendant(of: find.byType(AgonFrame), matching: matching);
}

Finder _findTool(String label) {
  return _findInFrame(
    find.byWidgetPredicate(
      (Widget widget) => widget is AppIconButton && widget.label == label,
    ),
  );
}

Future<AppNavigation> _openPopup(
  WidgetTester tester, {
  required Size size,
  required AppDependencies dependencies,
}) async {
  await dependencies.agonPlacementStore.savePlacement(AgonPlacement.popup);
  await tester.pumpWidget(const SizedBox.shrink());
  final AppNavigation navigation = await pumpApp(
    tester,
    size: size,
    route: const SectionRoute(AppSection.tasks),
    dependencies: dependencies,
  );
  navigation.openAgon();
  await pumpFrames(tester);
  return navigation;
}

Size _randomWindowOn(Random random, TargetPlatform platform) {
  final double height = randomWidth(
    random,
    least: _smallestHeight,
    most: _largestHeight,
  );
  return Size(windowSizeOn(platform).width, height);
}

void main() {
  testWidgets('test_build_header_property_stands_as_on_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270311);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _openPopup(
        tester,
        size: _randomWindowOn(random, defaultTargetPlatform),
        dependencies: buildGalleryDependencies(),
      );

      final Rect place = tester.getRect(
        _findInFrame(find.byType(AgonPlaceSelect)),
      );
      final Rect newChat = tester.getRect(_findTool('New chat'));
      final Rect close = tester.getRect(_findTool('Close'));
      final Rect chat = tester.getRect(find.byType(AgonChatView));
      expect(newChat.left - place.right, closeTo(_headerGap, _tolerance));
      expect(close.left - newChat.right, closeTo(_headerGap, _tolerance));
      expect(chat.top - close.bottom, closeTo(_chatGap, _tolerance));

      final Finder agonIcon = _findInFrame(
        find.byWidgetPredicate(
          (Widget widget) =>
              widget is AppIcon && widget.kind == AppIconKind.agon,
        ),
      );
      expect(
        tester.getSize(agonIcon.first),
        const Size.square(_agonIconExtent),
      );
    }
  }, variant: onPhoneAndDesktop);

  testWidgets('test_build_introduction_property_has_room_as_on_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270312);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _openPopup(
        tester,
        size: _randomWindowOn(random, defaultTargetPlatform),
        dependencies: buildGalleryDependencies(),
      );

      final Rect chat = tester.getRect(find.byType(AgonChatView));
      final Rect words = tester.getRect(
        find.textContaining('Tell me what you want'),
      );
      final Rect firstIdea = tester.getRect(
        _findInFrame(find.byType(AppButton)).first,
      );
      expect(
        words.topLeft - chat.topLeft,
        const Offset(_introductionPadding, _introductionPadding),
      );
      expect(
        firstIdea.left - chat.left,
        closeTo(_introductionPadding, _tolerance),
      );
      expect(
        firstIdea.top - words.bottom,
        closeTo(_introductionGap, _tolerance),
      );
    }
  }, variant: onPhoneAndDesktop);

  testWidgets('test_build_popup_property_a_long_chat_fills_its_share', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270313);
    final double heightShare = defaultTargetPlatform == phonePlatform
        ? _phoneHeightShare
        : _desktopHeightShare;

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedAgon agon = ScriptedAgon();
      final AppDependencies dependencies = agon.joinTo(
        buildGalleryDependencies(),
      );
      final Size window = _randomWindowOn(random, defaultTargetPlatform);
      await _openPopup(tester, size: window, dependencies: dependencies);
      await dependencies.agonRepository.sendMessage('word ' * _manyWords);
      await pumpFrames(tester);

      final double frameHeight = tester
          .getSize(
            find.descendant(
              of: find.byType(AgonPopup),
              matching: find.byType(AgonFrame),
            ),
          )
          .height;
      final double roomHeight = tester.getSize(find.byType(AgonHost)).height;
      expect(
        frameHeight + 2 * _popupPadding,
        closeTo(roomHeight * heightShare, 2 * _tolerance),
      );
    }
  }, variant: onPhoneAndDesktop);
}
