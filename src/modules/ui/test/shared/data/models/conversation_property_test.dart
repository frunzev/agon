import 'dart:math';

import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/list_copy_properties.dart';
import '../../bridge/support/random_moments.dart';
import 'support/domain_model_properties.dart';
import 'support/random_run_records.dart';

List<ChatMessage> _randomMessages(Random random) {
  return randomRecordsOf(random, randomChatMessage);
}

ModelFieldValues _randomConversationFields(Random random) {
  return <Object?>[
    _randomMessages(random),
    if (random.nextBool()) null else randomPreciseMoment(random),
    pickOne(random, AgentActivity.values),
  ];
}

Conversation _buildConversation(ModelFieldValues fieldValues) {
  return Conversation(
    messages: fieldValues[0]! as List<ChatMessage>,
    linkLostAt: fieldValues[1] as DateTime?,
    agentActivity: fieldValues[2]! as AgentActivity,
  );
}

void main() {
  testModelConstructorProperties(
    ModelConstructor<Conversation>(
      testNamePrefix: 'test_conversation_constructor_property',
      seed: 690501,
      randomFieldValues: _randomConversationFields,
      construct: _buildConversation,
      readFieldValues: (Conversation conversation) => <Object?>[
        conversation.messages,
        conversation.linkLostAt,
        conversation.agentActivity,
      ],
    ),
  );

  testListCopyProperties(
    ListCopy<Conversation, ChatMessage>(
      testNamePrefix: 'test_conversation_constructor_property_messages',
      seed: 690511,
      buildElement: randomChatMessage,
      construct: (Random random, List<ChatMessage> messages) => Conversation(
        messages: messages,
        linkLostAt: null,
        agentActivity: pickOne(random, AgentActivity.values),
      ),
      readList: (Conversation conversation) => conversation.messages,
    ),
  );
}
