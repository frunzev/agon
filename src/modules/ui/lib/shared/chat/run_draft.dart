import 'package:agent_orchestration/shared/chat/message_draft.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';

typedef PickedChoice = ({String stepName, AgentChoice choice});

final class RunDraft {
  RunDraft({required FileAttaching attachFile})
    : files = MessageFiles(attachFile: attachFile);

  final MessageDraft message = MessageDraft();
  final MessageFiles files;
  PickedChoice? picked;

  void dispose() {
    message.dispose();
    files.dispose();
  }
}
