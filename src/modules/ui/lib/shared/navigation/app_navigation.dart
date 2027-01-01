import 'package:agent_orchestration/shared/chat/message_draft.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/chat/run_draft.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';

typedef RouteAdmission = bool Function(AppRoute route);

const String _firstPageClosingProblem =
    'The first page of a section cannot be closed';

bool _admitEveryRoute(AppRoute route) {
  return true;
}

bool _admitRunPages(AppRoute route) {
  return route is TaskRunRoute ||
      route is ProjectFilesRoute ||
      route is RepositoryFileRoute;
}

final class AppNavigation extends ChangeNotifier {
  AppNavigation({required AppRoute initialRoute})
    : this._admitting(initialRoute: initialRoute, canOpen: _admitEveryRoute);

  AppNavigation.limitedToRunPages({required RunId runId})
    : this._admitting(
        initialRoute: TaskRunRoute(runId),
        canOpen: _admitRunPages,
      );

  AppNavigation._admitting({
    required AppRoute initialRoute,
    required this.canOpen,
  }) : _routes = List<AppRoute>.unmodifiable(<AppRoute>[initialRoute]);

  final RouteAdmission canOpen;
  List<AppRoute> _routes;
  final FocusNode agonMessageFocus = FocusNode();
  final MessageDraft agonDraft = MessageDraft();
  final Map<RunId, RunDraft> _runDrafts = <RunId, RunDraft>{};
  bool _isAgonOpen = false;

  List<AppRoute> get routes => _routes;

  bool get isAgonOpen => _isAgonOpen;

  TextEditingController get agonMessage => agonDraft.text;

  AppRoute get currentRoute => _routes.last;

  RunDraft openRunDraft(RunId runId, {required FileAttaching attachFile}) {
    return _runDrafts.putIfAbsent(
      runId,
      () => RunDraft(attachFile: attachFile),
    );
  }

  void openAgon() {
    _isAgonOpen = true;
    notifyListeners();
  }

  void askAgon() {
    openAgon();
    agonMessageFocus.requestFocus();
  }

  void askAgonAbout(String request) {
    final String typedMessage = agonMessage.text.trimRight();
    final String message = typedMessage.isEmpty
        ? request
        : '$typedMessage\n$request';
    agonMessage.value = TextEditingValue(
      text: message,
      selection: TextSelection.collapsed(offset: message.length),
    );
    askAgon();
  }

  void closeAgon() {
    _isAgonOpen = false;
    notifyListeners();
  }

  @override
  void dispose() {
    agonMessageFocus.dispose();
    agonDraft.dispose();
    for (final RunDraft draft in _runDrafts.values) {
      draft.dispose();
    }
    super.dispose();
  }

  void openRoute(AppRoute route) {
    _requireOpenable(route);
    if (route == currentRoute) {
      return;
    }

    _routes = List<AppRoute>.unmodifiable(<AppRoute>[..._routes, route]);
    notifyListeners();
  }

  void openSection(AppRoute sectionRoute) {
    _requireOpenable(sectionRoute);
    _routes = List<AppRoute>.unmodifiable(<AppRoute>[sectionRoute]);
    notifyListeners();
  }

  void replaceRoute(AppRoute route) {
    _requireOpenable(route);
    final List<AppRoute> below = _routes.sublist(0, _routes.length - 1);

    _routes = List<AppRoute>.unmodifiable(<AppRoute>[...below, route]);
    notifyListeners();
  }

  void closeMissingRecordPage(AppRoute missingRecordPage) {
    if (!_routes.contains(missingRecordPage)) {
      return;
    }

    final int pageIndex = _routes.indexOf(missingRecordPage);
    if (pageIndex == 0) {
      openSection(SectionRoute(missingRecordPage.section));
      return;
    }

    _routes = List<AppRoute>.unmodifiable(_routes.sublist(0, pageIndex));
    notifyListeners();
  }

  void closeRoute() {
    if (_routes.length < 2) {
      throw StateError(_firstPageClosingProblem);
    }

    _routes = List<AppRoute>.unmodifiable(
      _routes.sublist(0, _routes.length - 1),
    );
    notifyListeners();
  }

  void leaveRoute({required AppRoute whenFirst}) {
    if (_routes.length > 1) {
      closeRoute();
    } else {
      replaceRoute(whenFirst);
    }
  }

  void _requireOpenable(AppRoute route) {
    if (!canOpen(route)) {
      throw StateError('This window cannot open ${route.runtimeType}');
    }
  }

  void returnTo(AppRoute route) {
    final bool isDirectlyBelow =
        _routes.length > 1 && _routes[_routes.length - 2] == route;

    if (isDirectlyBelow) {
      closeRoute();
    } else {
      replaceRoute(route);
    }
  }
}
