import 'dart:math';

import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'chat_inputs.dart';
import 'notification_counter.dart';

typedef ChatFixture = ({
  FakeChatRepository repository,
  FakeTaskRepository runs,
  List<Conversation> seeded,
  NotificationCounter notifications,
});

typedef MissingChatRun = ({ChatFixture fixture, RunId runId});

ChatFixture buildChatFixture(Random random) {
  return buildChatFixtureOver(random, randomConversations(random));
}

ChatFixture buildChatFixtureOver(Random random, List<Conversation> seeded) {
  final FakeTaskRepository runs = buildChatTaskRepository(random);
  final FakeChatRepository repository = FakeChatRepository(
    conversations: seeded,
    taskRepository: runs,
    clock: FixedClock(randomUtcMoment(random)),
  );
  final NotificationCounter notifications = NotificationCounter();
  repository.addListener(notifications.record);
  return (
    repository: repository,
    runs: runs,
    seeded: seeded,
    notifications: notifications,
  );
}

MissingChatRun buildChatFixtureWithMissingRun(Random random) {
  final ChatFixture fixture = buildChatFixture(random);
  return (fixture: fixture, runId: randomMissingChatRunId(random));
}

void expectConversationsKept(
  FakeChatRepository repository,
  List<Conversation> conversations,
) {
  for (final Conversation conversation in conversations) {
    final Conversation found = repository.findConversation(conversation.runId);
    expect(identical(found, conversation), isTrue);
  }
}
