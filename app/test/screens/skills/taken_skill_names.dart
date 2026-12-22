import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/form_finders.dart';

const String _takenSkillName = 'code-review';
const String _takenNameProblem =
    'A skill named $_takenSkillName already exists';

Future<void> expectSavingTakenSkillNameRefused(WidgetTester tester) async {
  await enterFieldText(tester, label: 'Name', text: _takenSkillName);
  await tapVisible(tester, find.text('Save skill'));
  await pumpFrames(tester);

  expect(find.text(_takenNameProblem), findsOne);
}
