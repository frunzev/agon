import 'package:agent_orchestration/shared/presentation/time_phrases.dart';

const String _sentenceEnd = '.';
const String _keptMessageText = 'Your message is still here.';

String describeLostLink(DateTime linkLostAt) {
  return 'Lost the direct link at ${formatClockTime(linkLostAt)}. '
      'Trying to reach it again. The agent keeps working, and your '
      'messages wait here.';
}

String describeMessageReader(String agentName) {
  return '$agentName reads your message';
}

String describeTakeover(String agentName) {
  return '$agentName takes over this task with your message';
}

String describeUnsentMessage(String explanation) {
  final String sentence = explanation.endsWith(_sentenceEnd)
      ? explanation
      : '$explanation$_sentenceEnd';
  return '$sentence $_keptMessageText';
}
