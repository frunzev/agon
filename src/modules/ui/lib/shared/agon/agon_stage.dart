import 'package:agent_orchestration/shared/agon/agon_task_view.dart';
import 'package:agent_orchestration/shared/agon/agon_typing.dart';
import 'package:agent_orchestration/shared/agon/agon_work.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/presentation/work_fields.dart';
import 'package:flutter/foundation.dart';

const String stoppedByUserProblem =
    'The user pressed stop, so this was not done';
const String _detailsLabel = 'Details';
const Duration _addingAStep = Duration(milliseconds: 500);

String describeFieldWriting(String fieldLabel) {
  if (fieldLabel == _detailsLabel) {
    return 'Writing what to do';
  }
  return 'Writing “$fieldLabel”';
}

enum _CarryingOut { nothing, commands, stopped }

final class AgonStage extends ChangeNotifier {
  _CarryingOut _carryingOut = _CarryingOut.nothing;
  AgonWork? _work;
  String? _taskMessage;
  String? _activity;
  WorkflowAgentId? _addingStepId;
  AgonTaskView? _taskView;

  bool get isCarryingOut => _carryingOut == _CarryingOut.commands;

  bool get isStopped => _carryingOut == _CarryingOut.stopped;

  AgonWork? get work => _work;

  String? get taskMessage => _taskMessage;

  String? get activity => _activity;

  WorkflowAgentId? get addingStepId => _addingStepId;

  AgonTaskView? get taskView => _taskView;

  void startCarryingOut() {
    _carryingOut = _CarryingOut.commands;
    notifyListeners();
  }

  void stopCarryingOut() {
    _carryingOut = _CarryingOut.stopped;
    notifyListeners();
  }

  void finishCarryingOut() {
    _carryingOut = _CarryingOut.nothing;
    _activity = null;
    _addingStepId = null;
    notifyListeners();
  }

  void open(AgonWork work) {
    _showWork(work);
  }

  Future<void> play(AgonWork work) async {
    final AgonWork? earlier = _work;
    final bool goesOn = earlier != null && earlier.kind == work.kind;
    final Set<String> shownFields = <String>{
      if (goesOn) ...earlier.fields.map(_identifyField),
    };
    final Set<WorkflowAgentId> shownSteps = <WorkflowAgentId>{
      if (goesOn) ...earlier.stepIds,
    };

    for (final ItemField field in work.fields) {
      if (shownFields.add(_identifyField(field))) {
        _activity = describeFieldWriting(field.label);
        _showPart(work, shownFields, shownSteps);
        await _waitOrRefuseWhenStopped(measureTyping(field.text));
      }
    }
    for (final WorkflowAgent step in work.steps) {
      if (shownSteps.add(step.id)) {
        _activity = 'Adding the step ${step.name}';
        _addingStepId = step.id;
        _showPart(work, shownFields, shownSteps);
        await _waitOrRefuseWhenStopped(_addingAStep);
      }
    }
    _activity = null;
    _addingStepId = null;
    _showWork(work);
  }

  Future<void> typeTaskMessage(String text) async {
    _taskMessage = text;
    notifyListeners();
    await _waitOrRefuseWhenStopped(measureTyping(text));
  }

  void finishTaskMessage() {
    _taskMessage = null;
    notifyListeners();
  }

  Future<void> showTasks(AgonTaskView view) async {
    _taskView = view;
    _activity = view.activity;
    notifyListeners();
    await _waitOrRefuseWhenStopped(measureTyping(view.words));

    _activity = null;
    notifyListeners();
  }

  void showActivity(String activity) {
    _activity = activity;
    notifyListeners();
  }

  void finishActivity() {
    _activity = null;
    notifyListeners();
  }

  void showAllTasks() {
    _taskView = null;
    notifyListeners();
  }

  void clear() {
    _work = null;
    _activity = null;
    notifyListeners();
  }

  Future<void> _waitOrRefuseWhenStopped(Duration waitingTime) async {
    await Future<void>.delayed(waitingTime);
    if (isStopped) {
      throw PeopleFacingRefusal(stoppedByUserProblem);
    }
  }

  String _identifyField(ItemField field) => '${field.label}\n${field.text}';

  void _showPart(
    AgonWork work,
    Set<String> shownFields,
    Set<WorkflowAgentId> shownSteps,
  ) {
    _showWork(
      work.copyWith(
        fields: <ItemField>[
          for (final ItemField field in work.fields)
            if (shownFields.contains(_identifyField(field))) field,
        ],
        steps: <WorkflowAgent>[
          for (final WorkflowAgent step in work.steps)
            if (shownSteps.contains(step.id)) step,
        ],
      ),
    );
  }

  void _showWork(AgonWork work) {
    _work = work;
    notifyListeners();
  }
}
