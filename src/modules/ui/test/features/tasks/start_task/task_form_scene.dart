import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/screens/random_page_windows.dart';

Future<void> pumpScrollingPage(
  WidgetTester tester, {
  required Random random,
  required Widget page,
}) async {
  await pumpPageInRandomWindow(
    tester,
    random: random,
    page: SingleChildScrollView(child: page),
  );
}
