import 'dart:async';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/new_items/new_item_texts.dart';
import 'package:agent_orchestration/screens/workflow_builder/builder_rules.dart';
import 'package:agent_orchestration/screens/workflow_builder/workflow_change_chat.dart';
import 'package:agent_orchestration/screens/workflow_builder/workflow_chat_panel.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'workflow_chat_panel_scene.dart';

const WorkflowId _workflowId = GalleryWorkflowIds.featurePipeline;

final class _PendingChanges {
  final List<Completer<Workflow>> pendingAnswers = <Completer<Workflow>>[];

  Future<Workflow> changeWorkflow(
    WorkflowId workflowId,
    String request,
    AgentKind agent,
  ) {
    final Completer<Workflow> answer = Completer<Workflow>();
    pendingAnswers.add(answer);
    return answer.future;
  }
}

Workflow _emptyWorkflow() {
  return Workflow(
    id: _workflowId,
    name: 'flow',
    availability: const AllWorkspaces(),
    agents: const <WorkflowAgent>[],
    connections: const <AgentConnection>[],
    signature: null,
  );
}

Future<void> _pumpPanel(
  WidgetTester tester, {
  required WorkflowChangeChat chat,
  required double width,
  VoidCallback? onClosed,
}) async {
  await pumpScrollableAtWidth(
    tester,
    width: width,
    child: WorkflowChatPanel(chat: chat, onClosed: onClosed ?? () {}),
  );
}

Finder _findSendButton() {
  return find.text(sendChangeLabel);
}

void main() {
  testWidgets('test_workflow_chat_panel_property_shows_every_message', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _PendingChanges changes = _PendingChanges();
      final WorkflowChangeChat chat = WorkflowChangeChat(
        workflowId: _workflowId,
        greeting: openWorkflowGreeting,
        changeWorkflow: changes.changeWorkflow,
      );
      final AgentKind agent = pickOne(random, AgentKind.values);
      chat.chooseAgent(agent);
      final String request = 'add ${randomWordPhrase(random)} step';
      final Future<void> sending = chat.send(request);
      changes.pendingAnswers.single.complete(_emptyWorkflow());
      await sending;

      await _pumpPanel(tester, chat: chat, width: randomPanelWidth(random));

      expect(find.text(chatPanelTitle), findsOneWidget);
      expect(find.text(openWorkflowGreeting), findsOneWidget);
      expect(find.text(request), findsOneWidget);
      expect(find.text(changeDoneReply), findsOneWidget);
      expect(find.text(agent.label), findsAtLeastNWidgets(1));
      expect(tester.takeException(), isNull);
      chat.dispose();
    }
  });

  testWidgets('test_workflow_chat_panel_property_working_hides_the_composer', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7202);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _PendingChanges changes = _PendingChanges();
      final WorkflowChangeChat chat = WorkflowChangeChat(
        workflowId: _workflowId,
        greeting: draftedWorkflowGreeting,
        changeWorkflow: changes.changeWorkflow,
      );
      final AgentKind agent = pickOne(random, AgentKind.values);
      chat.chooseAgent(agent);
      await _pumpPanel(tester, chat: chat, width: randomPanelWidth(random));
      expect(_findSendButton(), findsOneWidget);

      final Future<void> sending = chat.send(
        'add ${randomWordPhrase(random)} step',
      );
      await tester.pump();

      expect(find.text(describeChangeInProgress(agent)), findsOneWidget);
      expect(_findSendButton(), findsNothing);
      changes.pendingAnswers.single.complete(_emptyWorkflow());
      await sending;
      await tester.pump();
      expect(find.text(describeChangeInProgress(agent)), findsNothing);
      expect(_findSendButton(), findsOneWidget);
      chat.dispose();
    }
  });

  testWidgets('test_workflow_chat_panel_property_picker_chooses_agent', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7203);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkflowChangeChat chat = WorkflowChangeChat(
        workflowId: _workflowId,
        greeting: openWorkflowGreeting,
        changeWorkflow: _PendingChanges().changeWorkflow,
      );
      int closeCount = 0;
      await _pumpPanel(
        tester,
        chat: chat,
        width: randomPanelWidth(random),
        onClosed: () => closeCount += 1,
      );
      final AgentKind chosen = pickOne(random, AgentKind.values);

      final Finder picker = find.byType(SelectField<AgentKindChoice>);
      tester
          .widget<SelectField<AgentKindChoice>>(picker)
          .onChanged(AgentKindChoice(chosen));
      await tester.pump();
      await tester.tap(find.text('Done'));
      await tester.pump();

      expect(chat.agent, chosen);
      expect(closeCount, 1);
      chat.dispose();
    }
  });
}
