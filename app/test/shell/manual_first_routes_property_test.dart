import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/screens/jobs/job_form_screen.dart';
import 'package:agent_orchestration/screens/new_items/draft_with_agent_button.dart';
import 'package:agent_orchestration/screens/new_items/item_request_view.dart';
import 'package:agent_orchestration/screens/new_items/new_item_screen.dart';
import 'package:agent_orchestration/screens/rules/rule_form_screen.dart';
import 'package:agent_orchestration/screens/skills/skill_form_screen.dart';
import 'package:agent_orchestration/screens/tasks/task_form_screen.dart';
import 'package:agent_orchestration/screens/workflows/manual_workflow_screen.dart';
import 'package:agent_orchestration/screens/workflows/new_workflow_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/random_inputs.dart';

final Map<AppRoute, Type> _manualForms = <AppRoute, Type>{
  const NewTaskRoute(): TaskFormScreen,
  const NewJobRoute(): JobFormScreen,
  const NewSkillRoute(): SkillFormScreen,
  const NewRuleRoute(presetProjectId: null): RuleFormScreen,
  const NewRuleRoute(presetProjectId: GalleryProjectIds.docs): RuleFormScreen,
  const NewWorkflowTaskRoute(GalleryWorkflowIds.release): TaskFormScreen,
  const NewWorkflowRoute(): ManualWorkflowScreen,
};

const List<Type> _agentPages = <Type>[
  NewItemScreen,
  NewWorkflowScreen,
  ItemRequestView,
];

const List<AppRoute> _editRoutes = <AppRoute>[
  EditTaskRoute(GalleryTaskIds.cleanUpBranches),
  EditJobRoute(GalleryTaskIds.updateDependencies),
  EditSkillRoute(GallerySkillIds.gitCleanup),
  EditRuleRoute(RuleId('rule-follow-app-style-guide')),
];

AppRoute _findDraftingRoute(AppRoute formRoute) {
  if (formRoute is DraftableFormRoute) {
    return ItemDraftingRoute(formRoute);
  }
  return const WorkflowRequestRoute();
}

Type _findDraftingPage(AppRoute formRoute) {
  if (formRoute is DraftableFormRoute) {
    return NewItemScreen;
  }
  return NewWorkflowScreen;
}

Finder _findButton(String label) {
  return find.widgetWithText(AppButton, label);
}

Future<AppNavigation> _openRoute(
  WidgetTester tester, {
  required AppRoute route,
  required Size size,
}) async {
  final AppDependencies dependencies = buildGalleryDependencies();
  final AppNavigation navigation = await pumpApp(
    tester,
    size: size,
    route: SectionRoute(route.section),
    dependencies: dependencies,
  );
  navigation.openRoute(route);
  await pumpFrames(tester);
  return navigation;
}

Future<void> _tapButton(WidgetTester tester, String label) async {
  await tapVisible(tester, _findButton(label));
  await pumpFrames(tester);
}

Size _randomSize(Random random) {
  return pickOne(random, <Size>[phoneSize, desktopSize]);
}

typedef _OpenedManualForm = ({
  AppRoute route,
  AppNavigation navigation,
  List<AppRoute> formRoutes,
});

Future<_OpenedManualForm> _openRandomManualForm(
  WidgetTester tester,
  Random random,
) async {
  final AppRoute route = pickOne(random, _manualForms.keys.toList());
  final AppNavigation navigation = await _openRoute(
    tester,
    route: route,
    size: _randomSize(random),
  );
  return (route: route, navigation: navigation, formRoutes: navigation.routes);
}

void main() {
  testWidgets('test_build_route_screen_property_new_routes_open_manual_form', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(55001);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppRoute route = pickOne(random, _manualForms.keys.toList());

      await _openRoute(tester, route: route, size: _randomSize(random));

      expect(find.byType(_manualForms[route]!), findsOneWidget);
      for (final Type agentPage in _agentPages) {
        expect(find.byType(agentPage), findsNothing, reason: '$route');
      }
      expect(_findButton(draftWithAgentLabel), findsOneWidget);
    }
  });

  testWidgets('test_draft_with_agent_property_opens_drafting_above_form', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(55002);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedManualForm form = await _openRandomManualForm(
        tester,
        random,
      );

      await _tapButton(tester, draftWithAgentLabel);

      expect(form.navigation.routes, <AppRoute>[
        ...form.formRoutes,
        _findDraftingRoute(form.route),
      ]);
      expect(find.byType(_findDraftingPage(form.route)), findsOneWidget);
    }
  });

  testWidgets('test_return_to_form_property_add_manually_keeps_typed_form', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(55003);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedManualForm form = await _openRandomManualForm(
        tester,
        random,
      );
      final String typed = 'typed-$i-${random.nextInt(1000)}';
      await tester.enterText(find.byType(TextField).first, typed);
      await tester.pump();
      await _tapButton(tester, draftWithAgentLabel);

      await _tapButton(tester, addManuallyLabel);

      expect(form.navigation.routes, form.formRoutes);
      expect(find.byType(_manualForms[form.route]!), findsOneWidget);
      expect(find.text(typed), findsOneWidget);
      expect(find.byType(_findDraftingPage(form.route)), findsNothing);
    }
  });

  testWidgets('test_build_route_screen_property_edit_forms_offer_no_agent', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(55004);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppRoute route = pickOne(random, _editRoutes);

      await _openRoute(tester, route: route, size: _randomSize(random));

      expect(_findButton(draftWithAgentLabel), findsNothing, reason: '$route');
      for (final Type agentPage in _agentPages) {
        expect(find.byType(agentPage), findsNothing);
      }
    }
  });
}
