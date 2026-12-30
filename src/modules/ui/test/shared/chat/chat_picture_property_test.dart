import 'dart:math';
import 'dart:typed_data';

import 'package:agent_orchestration/shared/chat/attached_files_view.dart';
import 'package:agent_orchestration/shared/chat/attached_picture.dart';
import 'package:agent_orchestration/shared/chat/chat_message_views.dart';
import 'package:agent_orchestration/shared/chat/chat_picture.dart';
import 'package:agent_orchestration/shared/chat/file_chips.dart';
import 'package:agent_orchestration/shared/chat/picture_window.dart';
import 'package:agent_orchestration/shared/chat/unreadable_picture.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:agent_orchestration/shared/widgets/log_block.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/attached_file_samples.dart';
import '../../support/gallery/gallery_file_texts.dart';
import '../../support/picture_samples.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const int _roundCount = 6;
const int _mostFiles = 5;
const int _shortestCutPicture = 20;
const int _firstFileNumber = 5000;
const int _widestPicture = 900;
const int _shortestTallPicture = 1000;
const int _heightStep = 100;
const int _openedPictures = 2;
const List<String> _pictureExtensions = <String>['png', 'JPG', 'gif', 'webp'];
const List<String> _otherExtensions = <String>['txt', 'pdf', 'dart'];

AttachedFile _nameFile(int number, String extension) {
  return AttachedFile(
    id: buildAttachedFileId(_firstFileNumber + number),
    name: 'file-$number.$extension',
  );
}

Future<void> _pumpFiles(
  WidgetTester tester,
  Random random, {
  required List<AttachedFile> files,
  required PictureReading readPicture,
}) async {
  PaintingBinding.instance.imageCache.clear();
  await pumpScrollableAtWidth(
    tester,
    width: randomWidth(random, least: narrowestWidth, most: widestWidth),
    child: AttachedFilesView(files: files, readPicture: readPicture),
  );
  await decodePictures(tester);
}

Future<void> _openPicture(WidgetTester tester, AttachedFile file) async {
  final Finder picture = find.descendant(
    of: find.widgetWithText(ChatPicture, file.name),
    matching: find.byType(Image),
  );
  await tester.ensureVisible(picture);
  await tester.tap(picture);
  await tester.pumpAndSettle();
  await decodePictures(tester);
}

Future<void> _closePicture(WidgetTester tester) async {
  await tester.tap(find.byTooltip(closePictureLabel));
  await tester.pumpAndSettle();
}

PictureReading _readBroken(Random random) {
  final int cutLength = _shortestCutPicture + random.nextInt(64);
  final Uint8List cut = Uint8List.fromList(
    galleryIconBytes.sublist(0, cutLength),
  );
  return pickOne(random, <PictureReading>[
    (AttachedFile _) async => cut,
    (AttachedFile _) async => Uint8List(0),
    (AttachedFile file) async => throw PeopleFacingRefusal(file.name),
  ]);
}

void main() {
  testWidgets('test_build_property_pictures_are_drawn_and_others_are_named', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(91101);
    for (int i = 0; i < _roundCount; i += 1) {
      final List<AttachedFile> pictures = <AttachedFile>[
        for (int number = 0; number < random.nextInt(_mostFiles); number += 1)
          _nameFile(number, pickOne(random, _pictureExtensions)),
      ];
      final List<AttachedFile> others = <AttachedFile>[
        for (int number = 0; number < random.nextInt(_mostFiles); number += 1)
          _nameFile(_mostFiles + number, pickOne(random, _otherExtensions)),
      ];

      await _pumpFiles(
        tester,
        random,
        files: <AttachedFile>[...others, ...pictures]..shuffle(random),
        readPicture: readSamplePicture,
      );

      expect(tester.takeException(), isNull);
      expect(find.byType(ChatPicture), findsNWidgets(pictures.length));
      for (final AttachedFile picture in pictures) {
        expect(findPictureInChat(picture.name), findsOneWidget);
      }
      for (final AttachedFile other in others) {
        expect(find.widgetWithText(FileChips, other.name), findsOneWidget);
      }
    }
  });

  testWidgets('test_build_unreadable_picture_property_a_broken_picture_'
      'keeps_its_name', (WidgetTester tester) async {
    final Random random = seededRandom(91102);
    for (int i = 0; i < _roundCount; i += 1) {
      final AttachedFile file = _nameFile(i, 'png');

      await _pumpFiles(
        tester,
        random,
        files: <AttachedFile>[file],
        readPicture: _readBroken(random),
      );

      expect(tester.takeException(), isNull);
      expect(find.text(file.name), findsOneWidget);
      expect(find.text(unreadablePictureText), findsOneWidget);
      expect(findPictureInChat(file.name), findsNothing);
    }
  });

  testWidgets('test_load_image_property_a_failed_picture_is_read_again', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(91103);
    for (int i = 0; i < _roundCount; i += 1) {
      final AttachedFile file = _nameFile(i, 'png');
      final List<AttachedFile> files = <AttachedFile>[file];
      await _pumpFiles(
        tester,
        random,
        files: files,
        readPicture: _readBroken(random),
      );
      await _openPicture(tester, file);
      await tester.pumpWidget(const SizedBox.shrink());

      await pumpScrollableAtWidth(
        tester,
        width: phoneWidth,
        child: AttachedFilesView(files: files, readPicture: readSamplePicture),
      );
      await decodePictures(tester);

      expect(findPictureInChat(file.name), findsOneWidget);
      await _openPicture(tester, file);
      expect(findPictureInFullSize(file.name), findsOneWidget);
    }
  });

  testWidgets('test_show_picture_window_property_opens_and_closes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(91104);
    for (int i = 0; i < _roundCount; i += 1) {
      final AttachedFile file = _nameFile(i, 'png');
      final bool isBroken = random.nextBool();
      await _pumpFiles(
        tester,
        random,
        files: <AttachedFile>[file],
        readPicture: isBroken ? _readBroken(random) : readSamplePicture,
      );

      await _openPicture(tester, file);

      expect(tester.takeException(), isNull);
      expect(find.widgetWithText(PictureWindow, file.name), findsOneWidget);
      expect(
        findPictureInFullSize(file.name),
        isBroken ? findsNothing : findsOneWidget,
      );

      await _closePicture(tester);
      expect(find.byType(PictureWindow), findsNothing);
    }
  });

  testWidgets('test_show_picture_window_property_each_picture_opens_with_'
      'its_own_pixels', (WidgetTester tester) async {
    final Random random = seededRandom(91106);
    for (int i = 0; i < _roundCount; i += 1) {
      final Map<AttachedFile, Uint8List> contents =
          <AttachedFile, Uint8List>{};
      final Map<AttachedFile, Size> sizes = <AttachedFile, Size>{};
      for (int number = 0; number < _openedPictures; number += 1) {
        final AttachedFile file = _nameFile(number, 'png');
        final int width = 1 + random.nextInt(_widestPicture);
        final int extraHeight = random.nextInt(_heightStep);
        final int height =
            _shortestTallPicture + number * _heightStep + extraHeight;
        contents[file] = (await tester.runAsync(
          () => encodeSamplePicture(width: width, height: height),
        ))!;
        sizes[file] = Size(width.toDouble(), height.toDouble());
      }

      await _pumpFiles(
        tester,
        random,
        files: contents.keys.toList(),
        readPicture: (AttachedFile file) async => contents[file]!,
      );

      for (final AttachedFile file in contents.keys) {
        await _openPicture(tester, file);
        final RawImage opened = tester.widget(
          findPictureInFullSize(file.name),
        );
        final double openedWidth = opened.image!.width.toDouble();
        final double openedHeight = opened.image!.height.toDouble();
        expect(Size(openedWidth, openedHeight), sizes[file]);
        await _closePicture(tester);
      }
    }
  });

  testWidgets('test_agent_message_view_property_the_words_and_the_picture_'
      'show', (WidgetTester tester) async {
    final Random random = seededRandom(91105);
    for (int i = 0; i < _roundCount; i += 1) {
      final AttachedFile file = _nameFile(i, 'png');
      final String words = pickOne(random, <String>['', 'Look at $i']);
      await pumpScrollableAtWidth(
        tester,
        width: desktopWidth,
        child: AgentMessageView(
          speaker: 'build-ios',
          text: writeAttachedFiles(text: words, files: <AttachedFile>[file]),
          cursor: CursorVisibility.hidden,
          readPicture: readSamplePicture,
        ),
      );
      await decodePictures(tester);

      expect(findPictureInChat(file.name), findsOneWidget);
      expect(find.textContaining(file.id, findRichText: true), findsNothing);
      if (words.isNotEmpty) {
        expect(find.text(words, findRichText: true), findsOneWidget);
      }
    }
  });
}
