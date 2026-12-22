import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/item_draft.dart';

import 'project_form_pumps.dart';

Future<DraftedProject> pumpFormWithRandomInitialProject(
  WidgetTester tester,
  Random random,
) async {
  final DraftedProject initial = randomInitialProject(random);
  await pumpProjectForm(
    tester,
    random,
    buildProjectForm(
      initialProject: initial,
      folderPicker: null,
      recorder: FormRecorder(),
      key: null,
    ),
  );
  return initial;
}
