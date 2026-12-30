import 'package:agent_orchestration/features/projects/browse_files/file_pickers.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/widget_harness.dart';

const Key repositoryPickerKey = ValueKey<String>('repository');
const Key branchPickerKey = ValueKey<String>('branch');
const double sizedPickerHeight = 10;

Future<void> pumpSizedFilePickers(
  WidgetTester tester, {
  required double width,
  required double repositoryWidth,
}) async {
  await pumpScrollableAtWidth(
    tester,
    width: width,
    child: FilePickers(
      repository: SizedBox(
        key: repositoryPickerKey,
        width: repositoryWidth,
        height: sizedPickerHeight,
      ),
      branch: const SizedBox(key: branchPickerKey, height: sizedPickerHeight),
    ),
  );
}
