import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_session.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/agon_item_arguments.dart';
import '../../../../support/answering_task_repository.dart';
import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';
import '../../../../support/scripted_agon.dart';
import 'agon_worker_rig.dart';

const String askedTaskTitle = 'Fix login';
const Duration _typingTime = Duration(seconds: 3);

final class AgonSessionRig {
  AgonSessionRig() {
    final AppDependencies base = buildGalleryDependencies();
    tasks = AnsweringTaskRepository(base.taskRepository as FakeTaskRepository);
    dependencies = agon.joinTo(
      replaceRepositories(base, taskRepository: tasks),
    );
    session = AgonSession(dependencies: dependencies);
  }

  final ScriptedAgon agon = ScriptedAgon();
  final AppNavigation navigation = AppNavigation(initialRoute: agonRigStart);
  late final AnsweringTaskRepository tasks;
  late final AppDependencies dependencies;
  late final AgonSession session;

  Future<RunId> askTaskAgent(WidgetTester tester) async {
    final AgonItem task = await saveAgonItem(
      kind: AgonItemKind.task,
      title: askedTaskTitle,
      dependencies: dependencies,
    );
    final Run run = await tasks.startTask(TaskId(task.id));
    agon.answerNext(
      writeAgonReply('', <JsonObject>[
        <String, Object?>{
          'command': 'send_chat_message',
          'run_id': run.id.value,
          'text': 'what is left?',
        },
      ]),
    );
    await session.sendUserMessage('ask what is left', navigation: navigation);
    await tester.pump();
    await tester.pump(_typingTime);
    await tester.pump(_typingTime);
    return run.id;
  }

  void endTaskRun(RunId runId, RunStatus status, String answer) {
    tasks.endRun(runId, status, <ChatMessage>[
      ChatMessage(
        at: dependencies.clock.now(),
        author: ChatAuthor.agent,
        text: answer,
        isError: false,
        waitingToSend: false,
      ),
    ]);
  }

  AgonNote? readLastNote() => readAgonNote(agon.receivedMessages.last);
}
