import 'package:flutter_test/flutter_test.dart';

const Duration _shortTime = Duration(milliseconds: 50);

Future<void> pumpUntilOver(WidgetTester tester, Future<void> work) async {
  bool isOver = false;
  final Future<void> ending = work.whenComplete(() => isOver = true);
  ending.ignore();
  while (!isOver) {
    await tester.pump(_shortTime);
  }
  await ending;
}
