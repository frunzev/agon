import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_chat_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart';

import 'library_wire_encoders.dart';

Object? encodeSkillReply(Object? decodedReply) {
  final Skill skill = decodedReply! as Skill;
  return encodeSkill(skill);
}

Object? encodeSkillListReply(Object? decodedReply) {
  final List<Skill> skills = decodedReply! as List<Skill>;
  return encodeEach(skills, encodeSkill);
}

Object? encodeRuleReply(Object? decodedReply) {
  final Rule rule = decodedReply! as Rule;
  return encodeRule(rule);
}

Object? encodeRuleListReply(Object? decodedReply) {
  final List<Rule> rules = decodedReply! as List<Rule>;
  return encodeEach(rules, encodeRule);
}

Object? encodeTaskReply(Object? decodedReply) {
  final Task task = decodedReply! as Task;
  return encodeTask(task);
}

Object? encodeRunReply(Object? decodedReply) {
  final Run run = decodedReply! as Run;
  return encodeRun(run);
}

Object? encodeRunListReply(Object? decodedReply) {
  final List<Run> runs = decodedReply! as List<Run>;
  return encodeEach(runs, encodeRun);
}

Object? encodeChatMessageReply(Object? decodedReply) {
  final ChatMessage message = decodedReply! as ChatMessage;
  return encodeChatMessage(message);
}
