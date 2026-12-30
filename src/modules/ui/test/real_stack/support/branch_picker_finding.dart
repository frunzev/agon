import 'package:agent_orchestration/features/projects/browse_files/file_pickers.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

Finder findBranchPicker(String chosenBranch) {
  return find.byWidgetPredicate(
    (Widget widget) =>
        widget is BranchPicker && widget.chosenBranch == chosenBranch,
  );
}
