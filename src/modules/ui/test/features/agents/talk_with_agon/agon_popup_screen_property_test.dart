import 'dart:async';
import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_popup_screen.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/desktop_question_card.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/private_button.dart';
import 'package:agent_orchestration/features/main_window/windows/agon_popup_app.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_button_style.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/context_chip.dart';
import 'package:agent_orchestration/shared/widgets/icon_button_shape.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';
import 'support/desktop_windows.dart';

const String _nativePopupFile = 'macos/Runner/WindowChannel.swift';
const Map<TargetPlatform, double> _roomsAboveHeader = <TargetPlatform, double>{
  TargetPlatform.macOS: 32,
  TargetPlatform.linux: 12,
};

String _randomMessage(Random random) {
  return 'Please ${randomWordPhrase(random)}'.trim();
}

void main() {
  testWidgets('test_agon_popup_property_both_windows_show_every_message', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DesktopWindows windows = await openWindowsWithPopup(tester);
      final List<String> messages = <String>[];
      for (int message = 0; message < 3; message += 1) {
        final Finder writingWindow = pickOne(random, <Finder>[
          windows.popup,
          windows.mainWindow,
        ]);
        messages.add('Message $message ${randomWordPhrase(random)}'.trim());
        await windows.writeIn(writingWindow, messages.last);
      }

      expect(windows.agon.receivedMessages, hasLength(messages.length));
      for (final Finder window in <Finder>[
        windows.popup,
        windows.mainWindow,
      ]) {
        expect(findInAgonChat(window, messages.last), findsOneWidget);
      }
    }
  });

  testWidgets(
    'test_agon_popup_property_a_step_is_done_once_with_two_windows',
    (WidgetTester tester) async {
      final Random random = seededRandom(6702);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final DesktopWindows windows = await openWindowsWithPopup(tester);
        windows.agon.keepWorking();
        await windows.writeIn(windows.popup, _randomMessage(random));
        windows.agon.answerNext(
          writeAgonReply('', <JsonObject>[
            <String, Object?>{'command': 'list_tasks'},
          ]),
        );
        await windows.writeIn(windows.mainWindow, _randomMessage(random));
        await pumpFrames(tester);

        expect(windows.agon.lookUps, hasLength(1));
      }
    },
  );

  testWidgets('test_private_button_property_it_follows_the_control', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6703);
    final DesktopWindows windows = await openWindowsWithPopup(tester);
    final DesktopControl control = windows.rig!.control;

    for (int i = 0; i < propertyIterations; i += 1) {
      final bool wasPrivate = control.isPrivate;
      if (random.nextBool()) {
        await tester.tap(find.byType(PrivateButton));
        expect(control.isPrivate, !wasPrivate);
      } else if (random.nextBool()) {
        control.turnPrivateOn();
      } else {
        control.turnPrivateOff();
      }
      await tester.pump();

      expect(
        find.text(control.isPrivate ? seesNothingText : seesScreenText),
        findsOneWidget,
      );
    }
  });

  testWidgets('test_private_button_property_private_looks_as_on_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6706);
    final DesktopWindows windows = await openWindowsWithPopup(tester);
    final DesktopControl control = windows.rig!.control;

    for (int i = 0; i < propertyIterations; i += 1) {
      if (random.nextBool()) {
        control.turnPrivateOn();
      } else {
        control.turnPrivateOff();
      }
      await tester.pump();

      final AppButton button = tester.widget<AppButton>(
        find.descendant(
          of: find.byType(PrivateButton),
          matching: find.byType(AppButton),
        ),
      );
      final ContextChip chip = tester.widget<ContextChip>(
        find.descendant(of: windows.popup, matching: find.byType(ContextChip)),
      );
      expect(
        button.tone,
        control.isPrivate ? ButtonTone.pressed : ButtonTone.secondary,
      );
      expect(
        chip.icon,
        control.isPrivate ? AppIconKind.lock : AppIconKind.eye,
      );
    }
  });

  testWidgets('test_build_frame_property_header_buttons_stand_apart', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6707);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DesktopWindows windows = await openWindowsWithPopup(tester);
      if (random.nextBool()) {
        windows.rig!.control.turnPrivateOn();
      }
      await windows.writeIn(windows.popup, _randomMessage(random));

      final Rect private = tester.getRect(find.byType(PrivateButton));
      final Rect fullApp = tester.getRect(find.byTooltip(openFullAppLabel));
      expect(fullApp.left - private.right, AppSpacing.space1);
      final AppIconButton fullAppButton = tester.widget<AppIconButton>(
        find.ancestor(
          of: find.byTooltip(openFullAppLabel),
          matching: find.byType(AppIconButton),
        ),
      );
      expect(fullAppButton.shape, IconButtonShape.round);
    }
  });

  testWidgets(
    'test_agon_popup_app_property_the_header_stays_below_the_title_strip',
    (WidgetTester tester) async {
      await openWindowsWithPopup(tester);

      final Rect window = tester.getRect(find.byType(AgonPopupApp));
      final Rect header = tester.getRect(find.byType(PrivateButton));
      final String nativePopup = File(_nativePopupFile).readAsStringSync();
      expect(
        header.top - window.top,
        _roomsAboveHeader[defaultTargetPlatform],
      );
      expect(nativePopup, contains('styleMask.insert(.fullSizeContentView)'));
    },
    variant: TargetPlatformVariant(_roomsAboveHeader.keys.toSet()),
  );

  testWidgets(
    'test_desktop_question_property_only_the_pressed_answer_counts',
    (WidgetTester tester) async {
      final Random random = seededRandom(6704);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final DesktopWindows windows = await openWindowsWithPopup(tester);
        final DesktopControl control = windows.rig!.control;
        final DesktopQuestion question = DesktopQuestion(
          title: 'Send ${randomWordPhrase(random)}?',
          detail: 'To ${randomWordPhrase(random)}',
          place: randomText(random),
        );
        final String activity = 'Clicking ${randomWordPhrase(random)}';
        windows.dependencies.agonStage.showActivity(activity);
        DesktopAnswer? answer;
        unawaited(
          control.ask(question).then((DesktopAnswer given) => answer = given),
        );
        await pumpFrames(tester);

        final Finder window = pickOne(random, <Finder>[
          windows.popup,
          windows.mainWindow,
        ]);
        expect(find.text(question.title), findsNWidgets(2));
        expect(find.text(question.detail), findsNWidgets(2));
        expect(find.text(activity), findsNothing);
        expect(answer, isNull);

        final bool isApproved = random.nextBool();
        final Finder card = find.descendant(
          of: window,
          matching: find.byType(DesktopQuestionCard),
        );
        await tester.tap(
          find.descendant(
            of: card,
            matching: find.text(isApproved ? approveStepLabel : denyStepLabel),
          ),
        );
        await pumpFrames(tester);

        expect(
          answer,
          isApproved ? DesktopAnswer.approved : DesktopAnswer.denied,
        );
        expect(find.byType(DesktopQuestionCard), findsNothing);
        expect(find.text(activity), findsWidgets);
      }
    },
  );

  testWidgets('test_agon_popup_property_the_full_app_opens_from_the_popup', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6705);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DesktopWindows windows = await openWindowsWithPopup(tester);
      final String message = _randomMessage(random);
      await windows.writeIn(windows.popup, message);
      if (random.nextBool()) {
        await windows.closeMainWindow();
      }
      windows.navigation
        ..closeAgon()
        ..openSection(SectionRoute(pickOne(random, AppSection.values)));
      await pumpFrames(tester);

      await tester.tap(find.byTooltip(openFullAppLabel));
      await pumpFrames(tester);

      expect(windows.mainWindow, findsOneWidget);
      expect(findInAgonChat(windows.mainWindow, message), findsOneWidget);
    }
  });
}
