import 'dart:math';

import 'package:agent_orchestration/shared/chat/chat_message_views.dart';
import 'package:agent_orchestration/shared/chat/message_box_note.dart';
import 'package:agent_orchestration/shared/chat/unsent_message_note.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/random_width_pages.dart';
import '../../support/widget_harness.dart';

const double _widestPhoneWidth = LayoutSize.mediumMinimumWidth - 1;
const double _gapUnderTheBubble = 24;
const String _messageText = 'Also bump the build number.';

void main() {
  testWidgets(
    'test_message_box_note_property_the_icon_is_as_large_as_others',
    (WidgetTester tester) async {
      final Random random = seededRandom(270351);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final bool isPhone = i.isEven;
        final double width = await pumpAtRandomWidth(
          tester,
          random,
          least: isPhone ? narrowestWidth : LayoutSize.mediumMinimumWidth,
          most: isPhone ? _widestPhoneWidth : widestWidth,
          child: pickOne(random, <Widget>[
            MessageBoxNote(
              icon: AppIconKind.retry,
              text: randomWordPhrase(random),
            ),
            UnsentMessageNote(
              explanation: randomWordPhrase(random),
              onTryAgain: () {},
            ),
          ]),
        );

        expect(
          tester.getSize(find.byType(AppIcon)).width,
          AppSizes.iconFor(densityMeantByWidth(width)),
          reason: 'width $width',
        );
      }
    },
  );

  testWidgets('test_user_message_view_property_every_note_is_an_own_line', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270352);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool isWaiting = i.isEven;
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: UserMessageView(
          message: ChatMessage(
            at: DateTime.utc(2026, 11, 8, 14, 9),
            author: ChatAuthor.you,
            text: _messageText,
            isError: false,
            waitingToSend: isWaiting,
            readAt: isWaiting ? null : DateTime.utc(2026, 11, 8, 14, 10),
          ),
          runnerName: 'mac-studio',
          availableWidth: width,
          readPicture: (AttachedFile _) => throw UnimplementedError(),
        ),
      );

      final Finder bubble = find.ancestor(
        of: find.text(_messageText),
        matching: find.byType(Container),
      );
      final double gap =
          tester.getRect(find.byType(StatusLabel)).top -
          tester.getRect(bubble.first).bottom;
      expect(gap, _gapUnderTheBubble);
    }
  });
}
