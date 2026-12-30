import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/random_inputs.dart';

const List<AppRoute> _placesToMoveOn = <AppRoute>[
  SectionRoute(AppSection.devices),
  WorkspaceSwitcherRoute(),
  AgonWorkRoute(AppSection.skills),
];

void _moveOn(AppNavigation navigation, AppRoute place) {
  if (place is SectionRoute) {
    navigation.openSection(place);
  } else {
    navigation.openRoute(place);
  }
}

Future<void> checkMovingOnOutlastsHeldSave(
  WidgetTester tester, {
  required Random random,
  required AppNavigation navigation,
  required Completer<void> hold,
}) async {
  final List<AppRoute> otherPlaces = <AppRoute>[
    for (final AppRoute place in _placesToMoveOn)
      if (place != navigation.currentRoute) place,
  ];
  _moveOn(navigation, pickOne(random, otherPlaces));
  await pumpFrames(tester);
  final List<AppRoute> wentTo = navigation.routes;

  hold.complete();
  await pumpFrames(tester);

  expect(tester.takeException(), isNull);
  expect(navigation.routes, wentTo);
}
