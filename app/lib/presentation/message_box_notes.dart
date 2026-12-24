import 'package:agent_orchestration/presentation/time_phrases.dart';

String describeLostLink(DateTime linkLostAt) {
  return 'Lost the direct link at ${formatClockTime(linkLostAt)}. '
      'Trying the relay. The agent keeps working, and your messages '
      'wait here.';
}

String describeMessageReader(String agentName) {
  return '$agentName reads your message';
}
