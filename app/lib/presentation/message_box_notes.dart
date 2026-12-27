import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/presentation/time_phrases.dart';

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

String describeUnsentMessage(String explanation) {
  final String reason = capitalizeFirstLetter(explanation);
  final String sentence = reason.endsWith(_sentenceEnd)
      ? reason
      : '$reason$_sentenceEnd';
  return '$sentence $_keptMessageText';
}
