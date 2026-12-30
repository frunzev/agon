import 'package:agent_orchestration/features/tasks/run_task/conversation_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_activity.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation.dart';
import 'package:agent_orchestration/shared/chat/attached_picture.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter/widgets.dart';

class RunConversationView extends StatelessWidget {
  const RunConversationView({
    required this.run,
    required this.step,
    required this.conversation,
    required this.runnerName,
    required this.onFileOpened,
    required this.readPicture,
    this.closing = const <Widget>[],
    super.key,
  });

  final Run run;
  final RunStep step;
  final Conversation conversation;
  final String runnerName;
  final ValueChanged<String> onFileOpened;
  final PictureReading readPicture;
  final List<Widget> closing;

  @override
  Widget build(BuildContext context) {
    return ConversationView(
      run: run,
      entries: buildStepConversation(
        run: run,
        step: step,
        messages: conversation.messages,
      ),
      step: step,
      runnerName: runnerName,
      currentAction: describeStepActivity(
        run: run,
        step: step,
        conversation: conversation,
      ),
      onFileOpened: onFileOpened,
      readPicture: readPicture,
      closing: closing,
    );
  }
}
