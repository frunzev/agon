import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';

Future<AppNavigation> openFiles(
  WidgetTester tester, {
  required Size size,
  required ProjectFilesRoute route,
  AppDependencies? dependencies,
}) async {
  final AppNavigation navigation = await pumpApp(
    tester,
    size: size,
    route: route,
    dependencies: dependencies ?? buildGalleryDependencies(),
  );
  await pumpFrames(tester);
  return navigation;
}

Finder findPicker(String label) {
  return find.descendant(
    of: find.byWidgetPredicate(
      (Widget widget) => widget is FormFieldBlock && widget.label == label,
    ),
    matching: find.byType(SelectField<String>),
  );
}

Future<void> choosePickerOption(
  WidgetTester tester, {
  required String label,
  required String option,
}) async {
  await tester.ensureVisible(findPicker(label));
  await tester.pump();
  await tester.tap(findPicker(label));
  await pumpFrames(tester);
  await tester.tap(find.text(option).last);
  await pumpFrames(tester);
}
