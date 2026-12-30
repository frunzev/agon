import 'dart:math';

import 'package:agent_orchestration/shared/chat/file_chips.dart';
import 'package:agent_orchestration/shared/chat/message_file_views.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/attached_file_samples.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const int _roundCount = 6;
const int _mostFiles = 4;
const double _boxWidth = 480;

Future<AttachedFile> _attach(String path) async {
  return AttachedFile(id: path, name: path);
}

void main() {
  testWidgets('test_message_context_property_each_file_can_be_removed', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(91031);
    for (int i = 0; i < _roundCount; i += 1) {
      final List<String> names = <String>[
        for (int j = 0; j <= random.nextInt(_mostFiles); j += 1) 'file-$j.txt',
      ];
      FileSelectorPlatform.instance = ScriptedFileSelector(names);
      final MessageFiles files = MessageFiles(attachFile: _attach);
      await pumpScrollableAtWidth(
        tester,
        width: _boxWidth,
        child: ListenableBuilder(
          listenable: files,
          builder: (BuildContext context, Widget? _) {
            return Column(
              children: <Widget>[
                AddFileButton(files: files),
                MessageContext(contextRow: null, files: files),
              ],
            );
          },
        ),
      );
      expect(find.byType(FileChips), findsNothing);

      await tester.tap(find.byType(AddFileButton));
      await tester.pumpAndSettle();
      expect(files.files.length, names.length);

      final String removed = pickOne(random, names);
      await tester.tap(find.byTooltip('Remove $removed'));
      await tester.pumpAndSettle();

      for (final String name in names) {
        expect(
          find.text(name),
          name == removed ? findsNothing : findsOneWidget,
        );
      }
      await tester.pumpWidget(const SizedBox.shrink());
      files.dispose();
    }
  });
}
