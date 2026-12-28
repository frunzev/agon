import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/form_field_menus.dart';
import '../../support/form_finders.dart';
import '../../support/random_inputs.dart';

const Map<String, List<String>> _choices = <String, List<String>>{
  'Effort': <String>['Low', 'High'],
  'Runs on': <String>['mac-studio', 'office-server'],
  'Commands and pushes': <String>['Auto', 'Ask me'],
};

Future<AppNavigation> openSettingsPage(
  WidgetTester tester, {
  required AppRoute route,
  required AppDependencies dependencies,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  return await pumpApp(
    tester,
    size: desktopSize,
    route: route,
    dependencies: dependencies,
  );
}

Future<Map<String, String>> chooseQuickly(
  WidgetTester tester,
  Random random,
) async {
  final List<String> settings = _choices.keys.toList()..shuffle(random);
  final Map<String, String> chosen = <String, String>{
    for (final String setting in settings)
      setting: pickOne(random, _choices[setting]!),
  };
  for (final MapEntry<String, String> choice in chosen.entries) {
    await chooseInField(tester, label: choice.key, optionLabel: choice.value);
  }
  return chosen;
}

void expectShownChoices(Map<String, String> chosen) {
  for (final MapEntry<String, String> choice in chosen.entries) {
    expect(findFieldText(choice.key, choice.value), findsOneWidget);
  }
}
