import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_files.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/screens/requirements/requirements_chat.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../support/held_save_repositories.dart';
import '../../support/planned_refusal.dart';
import '../../support/refusing_work_repositories.dart';
import 'random_requirements.dart';
import 'requirements_board_rig.dart';

const AppRoute requirementsRoute = ProjectRequirementsRoute(
  projectId: GalleryProjectIds.acmeApp,
);

final class RequirementsScreenRig {
  RequirementsScreenRig(Random random)
    : samples = randomRequirementSamples(random) {
    final AppDependencies base = buildGalleryDependencies();
    tasks = base.taskRepository;
    dependencies = replaceRepositories(
      base,
      fileRepository: buildRequirementFiles(<String, List<RequirementSample>>{
        galleryAppRepositoryAddress: samples,
      }),
      taskRepository: RefusingTaskRepository(
        stored: HeldTaskRepository(stored: tasks, saveHold: taskHold),
        refusal: taskRefusal,
      ),
      chatRepository: RefusingChatRepository(
        stored: base.chatRepository,
        refusal: chatRefusal,
      ),
    );
  }

  final List<RequirementSample> samples;
  final SaveHold taskHold = SaveHold();
  final PlannedRefusal taskRefusal = PlannedRefusal();
  final PlannedRefusal chatRefusal = PlannedRefusal();
  late final TaskRepository tasks;
  late final AppDependencies dependencies;

  List<Run> listChats() {
    return <Run>[
      for (final Task task in tasks.listTasks())
        if (task.title == requirementsChatTitle) ...tasks.listRuns(task.id),
    ];
  }

  List<String> listMessages(Run chat) {
    final Conversation conversation = dependencies.chatRepository
        .findConversation(chat.id);
    return <String>[
      for (final ChatMessage message in conversation.messages)
        if (message.author == ChatAuthor.you) message.text,
    ];
  }

  Future<void> deleteChat(Run chat) async {
    await tasks.cancelRun(chat.id);
    await tasks.deleteTask(chat.taskId);
  }
}

Future<AppNavigation> openRequirementsApp(
  WidgetTester tester, {
  required Random random,
  required RequirementsScreenRig rig,
  required AppRoute route,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  final AppNavigation navigation = await pumpApp(
    tester,
    size: pickOne(random, const <Size>[phoneSize, desktopSize]),
    route: route,
    dependencies: rig.dependencies,
  );
  await pumpFrames(tester);
  return navigation;
}

Future<RequirementsScreenRig> openRandomRequirementsScreen(
  WidgetTester tester,
  Random random,
) async {
  final RequirementsScreenRig rig = RequirementsScreenRig(random);
  await openRequirementsApp(
    tester,
    random: random,
    rig: rig,
    route: requirementsRoute,
  );
  return rig;
}
