import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/screens/chat/chat_message_views.dart';
import 'package:agent_orchestration/screens/chat/conversation_view.dart';
import 'package:agent_orchestration/screens/chat/tool_call_view.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';
import 'package:agent_orchestration/widgets/log_block.dart';

import '../../support/random_inputs.dart';
import '../task_run/support/random_step_entries.dart';
import 'support/random_chat_conversations.dart';

const Size _tallWindow = Size(1400, 12000);
const double _tolerance = 0.5;
const String _runnerName = 'mac-studio';

Type _expectedViewType(StepConversationEntry entry) {
  return switch (entry) {
    AgentSpeechEntry() => AgentMessageView,
    PlainLogEntry() => LogLineView,
    ToolCallEntry() => ToolCallView,
    LoneToolOutputEntry() => LoneToolOutputView,
    PersonMessageEntry() => UserMessageView,
    ToolNoteEntry() => ToolNoteView,
  };
}

bool _isEntryViewType(Widget widget) {
  return widget is AgentMessageView ||
      widget is LogLineView ||
      widget is ToolCallView ||
      widget is LoneToolOutputView ||
      widget is UserMessageView ||
      widget is ToolNoteView;
}

bool _isToolView(Widget widget) {
  return widget is ToolCallView || widget is LoneToolOutputView;
}

bool _isInsideToolView(Element element) {
  final Finder toolViews = find.ancestor(
    of: find.byWidget(element.widget),
    matching: find.byWidgetPredicate(_isToolView),
  );
  return toolViews.evaluate().isNotEmpty;
}

double _readTop(Element element) {
  final RenderBox box = element.renderObject! as RenderBox;
  return box.localToGlobal(Offset.zero).dy;
}

int _compareTops(Element first, Element second) {
  return _readTop(first).compareTo(_readTop(second));
}

List<Element> _readEntryViewsTopDown(WidgetTester tester) {
  final List<Element> views = <Element>[
    for (final Element element
        in find.byWidgetPredicate(_isEntryViewType).evaluate())
      if (!_isInsideToolView(element)) element,
  ];
  views.sort(_compareTops);
  return views;
}

bool _isShownCursor(AgentMessageView view) {
  return view.cursor == CursorVisibility.shown;
}

bool _isWorkingLine(Widget widget) {
  return widget is AgentMessageView &&
      widget.text.isEmpty &&
      widget.cursor == CursorVisibility.shown;
}

Future<void> _pumpView(
  WidgetTester tester,
  List<StepConversationEntry> entries,
  AgentActivity activity,
) {
  return pumpChatWidget(
    tester,
    size: _tallWindow,
    child: ConversationView(
      entries: entries,
      runnerName: _runnerName,
      agentActivity: activity,
    ),
  );
}

typedef _ShownConversation = ({
  List<StepConversationEntry> entries,
  AgentActivity activity,
});

Future<_ShownConversation> _pumpRandomConversation(
  WidgetTester tester,
  Random random,
) async {
  final List<StepConversationEntry> entries = randomStepEntries(random);
  final AgentActivity activity = pickOne(random, AgentActivity.values);
  await _pumpView(tester, entries, activity);
  return (entries: entries, activity: activity);
}

Future<List<StepConversationEntry>> _pumpRandomIdleConversation(
  WidgetTester tester,
  Random random,
) async {
  final List<StepConversationEntry> entries = randomStepEntries(random);
  await _pumpView(tester, entries, AgentActivity.idle);
  return entries;
}

void main() {
  testWidgets('test_build_entry_property_each_entry_gets_its_own_view', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(84001);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<StepConversationEntry> entries =
          await _pumpRandomIdleConversation(tester, random);

      final List<Element> views = _readEntryViewsTopDown(tester);
      expect(views.length, entries.length);
      for (int index = 0; index < entries.length; index += 1) {
        expect(
          views[index].widget.runtimeType,
          _expectedViewType(entries[index]),
        );
      }
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_build_items_property_working_line_only_before_words', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(84002);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final _ShownConversation shown = await _pumpRandomConversation(
        tester,
        random,
      );

      final bool isWorkingBeforeWords =
          shown.activity == AgentActivity.replying &&
          (shown.entries.isEmpty || shown.entries.last is! AgentSpeechEntry);
      expect(
        find.byWidgetPredicate(_isWorkingLine),
        isWorkingBeforeWords ? findsOneWidget : findsNothing,
      );
    }
  });

  testWidgets('test_build_entry_property_only_newest_speech_has_a_cursor', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(84003);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final _ShownConversation shown = await _pumpRandomConversation(
        tester,
        random,
      );

      final List<AgentMessageView> speeches = <AgentMessageView>[
        for (final Element element in find.byType(AgentMessageView).evaluate())
          if ((element.widget as AgentMessageView).text.isNotEmpty)
            element.widget as AgentMessageView,
      ];
      final bool newestIsSpeech =
          shown.entries.isNotEmpty && shown.entries.last is AgentSpeechEntry;
      final int expectedCursors =
          shown.activity == AgentActivity.replying && newestIsSpeech ? 1 : 0;
      final int cursors = speeches.where(_isShownCursor).length;
      expect(cursors, expectedCursors);
    }
  });

  testWidgets('test_build_items_property_empty_and_idle_shows_empty_state', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(84004);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AgentActivity activity = pickOne(random, AgentActivity.values);

      await _pumpView(tester, const <StepConversationEntry>[], activity);

      final bool isIdle = activity == AgentActivity.idle;
      expect(find.byType(EmptyState), isIdle ? findsOneWidget : findsNothing);
      expect(
        find.byWidgetPredicate(_isWorkingLine),
        isIdle ? findsNothing : findsOneWidget,
      );
    }
  });

  testWidgets('test_build_separator_property_entries_are_one_gap_apart', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(84005);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _pumpRandomIdleConversation(tester, random);

      final List<Element> views = _readEntryViewsTopDown(tester);
      for (int index = 1; index < views.length; index += 1) {
        final Rect above = tester.getRect(
          find.byWidget(views[index - 1].widget),
        );
        final Rect below = tester.getRect(find.byWidget(views[index].widget));
        expect(
          below.top - above.bottom,
          closeTo(AppSpacing.space4, _tolerance),
        );
      }
    }
  });
}
