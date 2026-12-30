import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

const int _identifierSpan = 3;
const int _largestPushCount = 8;

AppRoute _randomRoute(Random random) {
  final int number = random.nextInt(_identifierSpan);
  final List<AppRoute> choices = <AppRoute>[
    const PairingCodeRoute(),
    AgonWorkRoute(pickOne(random, AppSection.values)),
    JobDetailRoute(TaskId('job-$number')),
    ProjectRoute(ProjectId('project-$number')),
    TaskDetailRoute(TaskId('task-$number')),
    TaskRunRoute(RunId('run-$number')),
    const WorkspaceSwitcherRoute(),
  ];
  return pickOne(random, choices);
}

AppNavigation _openRandomStack(Random random) {
  final AppNavigation navigation = AppNavigation(
    initialRoute: SectionRoute(pickOne(random, AppSection.values)),
  );
  final int pushCount = random.nextInt(_largestPushCount);
  for (int i = 0; i < pushCount; i += 1) {
    navigation.openRoute(_randomRoute(random));
  }
  return navigation;
}

void main() {
  testWidgets('test_ask_agon_property_opens_agon_and_focuses_its_box', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(52600);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppNavigation navigation = _openRandomStack(random);
      final List<AppRoute> routes = navigation.routes;
      await tester.pumpWidget(
        Focus(
          focusNode: navigation.agonMessageFocus,
          child: const SizedBox.shrink(),
        ),
      );
      if (random.nextBool()) {
        navigation.openAgon();
      }

      navigation.askAgon();
      await tester.pump();

      expect(navigation.isAgonOpen, isTrue);
      expect(navigation.agonMessageFocus.hasFocus, isTrue);
      expect(navigation.routes, routes);
      await tester.pumpWidget(const SizedBox.shrink());
      navigation.dispose();
    }
  });

  test('test_ask_agon_about_property_keeps_what_the_user_typed', () {
    final Random random = seededRandom(52609);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppNavigation navigation = _openRandomStack(random);
      final String typed = random.nextBool()
          ? ''
          : 'typed ${randomText(random)}';
      final String request = 'look at ${randomText(random)}';
      navigation.agonMessage.text = typed;

      navigation.askAgonAbout(request);

      final TextEditingValue message = navigation.agonMessage.value;
      expect(message.text, startsWith(typed.trimRight()));
      expect(message.text, endsWith(request));
      expect(message.text == request, typed.isEmpty);
      expect(message.selection.baseOffset, message.text.length);
      expect(navigation.isAgonOpen, isTrue);
      navigation.dispose();
    }
  });

  test('test_open_route_property_a_second_push_of_the_top_is_ignored', () {
    final Random random = seededRandom(52601);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppNavigation navigation = _openRandomStack(random);
      final AppRoute route = _randomRoute(random);
      navigation.openRoute(route);
      final List<AppRoute> routesAfterFirstPush = navigation.routes;
      int notificationCount = 0;
      navigation.addListener(() => notificationCount += 1);

      navigation.openRoute(route);

      expect(navigation.routes, routesAfterFirstPush, reason: '$route');
      expect(navigation.currentRoute, route);
      expect(notificationCount, 0);
    }
  });

  test('test_open_route_property_never_stacks_two_equal_routes', () {
    final Random random = seededRandom(52602);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppNavigation navigation = _openRandomStack(random);
      final int pushCount = random.nextInt(_largestPushCount);
      for (int push = 0; push < pushCount; push += 1) {
        final AppRoute topBefore = navigation.currentRoute;
        final int depthBefore = navigation.routes.length;
        final AppRoute route = _randomRoute(random);

        navigation.openRoute(route);

        final int expectedDepth = route == topBefore
            ? depthBefore
            : depthBefore + 1;
        expect(navigation.routes.length, expectedDepth);
        expect(navigation.currentRoute, route);
      }
      final List<AppRoute> routes = navigation.routes;
      for (int index = 1; index < routes.length; index += 1) {
        expect(routes[index], isNot(routes[index - 1]), reason: '$routes');
      }
    }
  });

  test('test_open_route_property_reopens_once_the_page_was_closed', () {
    final Random random = seededRandom(52603);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppNavigation navigation = _openRandomStack(random);
      final AppRoute route = _randomRoute(random);
      navigation.openRoute(route);
      final List<AppRoute> routesWithPage = navigation.routes;
      if (routesWithPage.length < 2) {
        continue;
      }

      navigation.closeRoute();
      navigation.openRoute(route);

      expect(navigation.routes, routesWithPage);
    }
  });
}
