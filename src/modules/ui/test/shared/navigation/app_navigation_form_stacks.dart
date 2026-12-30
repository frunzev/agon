import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';

import '../../support/random_inputs.dart';
import '../../support/route_stacks.dart';

const int _identifierSpan = 4;
const int _largestDepthBelowForm = 3;

typedef FormStack = ({List<AppRoute> below, AppRoute? newPage, AppRoute form});

AppRoute randomPageBelowForm(Random random) {
  final int number = random.nextInt(_identifierSpan);
  return pickOne(random, <AppRoute>[
    ProjectRoute(ProjectId('project-$number')),
    SkillDetailRoute(SkillId('skill-$number')),
    RuleDetailRoute(RuleId('rule-$number')),
    TaskRunRoute(RunId('run-$number')),
    const WorkspaceSwitcherRoute(),
  ]);
}

AppRoute _randomForm(Random random) {
  final int number = random.nextInt(_identifierSpan);
  return pickOne(random, <AppRoute>[
    ProjectRequirementsRoute(projectId: ProjectId('project-$number')),
    WorkflowChangeRoute(WorkflowId('workflow-$number')),
    TaskDetailRoute(TaskId('task-$number')),
    JobDetailRoute(TaskId('job-$number')),
  ]);
}

FormStack randomFormStack(Random random) {
  final List<AppRoute> below = <AppRoute>[
    SectionRoute(pickOne(random, AppSection.values)),
  ];
  final int depth = random.nextInt(_largestDepthBelowForm);
  for (int i = 0; i < depth; i += 1) {
    final AppRoute page = randomPageBelowForm(random);
    if (page != below.last) {
      below.add(page);
    }
  }
  final AppRoute? newPage = random.nextBool()
      ? AgonWorkRoute(pickOne(random, AppSection.values))
      : null;
  return (below: below, newPage: newPage, form: _randomForm(random));
}

List<AppRoute> listFormStackRoutes(FormStack stack) {
  final AppRoute? newPage = stack.newPage;
  return <AppRoute>[...stack.below, ?newPage, stack.form];
}

AppNavigation openFormStack(FormStack stack) {
  final AppNavigation navigation = AppNavigation(
    initialRoute: stack.below.first,
  );
  openRouteStack(navigation, listFormStackRoutes(stack));
  return navigation;
}

final class NotificationCounter {
  int count = 0;

  void countNotification() {
    count += 1;
  }
}

NotificationCounter listenForNotifications(AppNavigation navigation) {
  final NotificationCounter counter = NotificationCounter();
  navigation.addListener(counter.countNotification);
  return counter;
}
