import 'dart:async';
import 'dart:typed_data';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/desktop/computer.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';

const String unreadableScreenProblem = 'the screen cannot be read';
const ScreenElement agonPopup = ScreenElement(
  application: 'Agon',
  label: 'Approve',
  isPartOfThisApp: true,
  holdsSecret: false,
);

typedef TimePassing = Future<void> Function();

abstract interface class ComputerWatcher {
  void seeFocusRead(ScreenElement? element);

  void seePlaceRead(ScreenPoint point, ScreenElement? element);

  void seePicture();

  void seeOpening();

  void seePlaceTouched(ScreenPoint point);

  void seeKeysUsed();
}

final class PretendComputer implements Computer {
  final Map<ScreenPoint, ScreenElement> elements =
      <ScreenPoint, ScreenElement>{};
  ScreenElement? focusedElement;
  bool isFocusReadable = true;
  ComputerWatcher? watcher;
  TimePassing? letTimePass;
  Duration? timeUntilReturn = Duration.zero;
  bool _isCoveredByPopup = false;

  int pictureCount = 0;
  final List<String> openedApplications = <String>[];
  final List<ScreenPoint> pointedPlaces = <ScreenPoint>[];
  final List<ScreenPoint> clickedPlaces = <ScreenPoint>[];
  final List<int> scrolledLines = <int>[];
  final List<List<String>> pressedKeys = <List<String>>[];
  final Map<String, String> _typedTexts = <String, String>{};
  final Set<String?> touchedApplications = <String?>{};

  int get stepCount {
    return openedApplications.length +
        pointedPlaces.length +
        clickedPlaces.length +
        scrolledLines.length +
        pressedKeys.length +
        _typedTexts.length;
  }

  bool get isUntouched => pictureCount == 0 && stepCount == 0;

  ScreenElement? get elementInFront {
    return _isCoveredByPopup ? agonPopup : focusedElement;
  }

  ScreenElement? readElementAt(ScreenPoint point) {
    return _isCoveredByPopup ? agonPopup : elements[point];
  }

  void coverWithPopup() {
    _isCoveredByPopup = true;
  }

  void closePopup() {
    _isCoveredByPopup = false;
  }

  String readTypedText(String application) => _typedTexts[application] ?? '';

  @override
  Future<Uint8List> takePicture() async {
    watcher?.seePicture();
    pictureCount += 1;
    await letTimePass?.call();
    return Uint8List.fromList(<int>[pictureCount % 256]);
  }

  @override
  Future<ScreenElement?> readFocusedElement() async {
    await letTimePass?.call();
    if (!isFocusReadable) {
      throw PeopleFacingRefusal(unreadableScreenProblem);
    }
    watcher?.seeFocusRead(elementInFront);
    return elementInFront;
  }

  @override
  Future<void> bringFormerApplicationToFront() async {
    final Duration? waitingTime = timeUntilReturn;
    if (waitingTime == Duration.zero) {
      closePopup();
    } else if (waitingTime != null) {
      Timer(waitingTime, closePopup);
    }
  }

  @override
  Future<ScreenElement?> findElementAt(ScreenPoint point) async {
    await letTimePass?.call();
    final ScreenElement? element = readElementAt(point);
    watcher?.seePlaceRead(point, element);
    return element;
  }

  @override
  Future<void> openApplication(String name) async {
    watcher?.seeOpening();
    openedApplications.add(name);
    await letTimePass?.call();
  }

  @override
  Future<void> movePointer(ScreenPoint point) async {
    watcher?.seePlaceTouched(point);
    pointedPlaces.add(point);
    touchedApplications.add(readElementAt(point)?.application);
    await letTimePass?.call();
  }

  @override
  Future<void> click(ScreenPoint point) async {
    watcher?.seePlaceTouched(point);
    clickedPlaces.add(point);
    touchedApplications.add(readElementAt(point)?.application);
    focusedElement = elements[point];
    await letTimePass?.call();
  }

  @override
  Future<void> typeText(String text) async {
    watcher?.seeKeysUsed();
    final String application = elementInFront?.application ?? '';
    touchedApplications.add(application);
    _typedTexts[application] = '${readTypedText(application)}$text';
    await letTimePass?.call();
  }

  @override
  Future<void> pressKeys(List<String> keys) async {
    watcher?.seeKeysUsed();
    pressedKeys.add(keys);
    touchedApplications.add(elementInFront?.application);
    await letTimePass?.call();
  }

  @override
  Future<void> scroll(ScreenPoint point, {required int lines}) async {
    watcher?.seePlaceTouched(point);
    scrolledLines.add(lines);
    touchedApplications.add(readElementAt(point)?.application);
    await letTimePass?.call();
  }
}
