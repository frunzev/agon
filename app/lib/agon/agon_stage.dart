import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/agon/agon_typing.dart';
import 'package:agent_orchestration/agon/agon_work.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/presentation/work_fields.dart';

const Duration _addingAStep = Duration(milliseconds: 500);

final class AgonStage extends ChangeNotifier {
  AgonWork? _work;
  String? _taskMessage;

  AgonWork? get work => _work;

  String? get taskMessage => _taskMessage;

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
        _showPart(work, shownFields, shownSteps);
        await Future<void>.delayed(measureTyping(field.text));
      }
    }
    for (final WorkflowAgentId stepId in work.stepIds) {
      if (shownSteps.add(stepId)) {
        _showPart(work, shownFields, shownSteps);
        await Future<void>.delayed(_addingAStep);
      }
    }
    _showWork(work);
  }

  Future<void> typeTaskMessage(String text) async {
    _taskMessage = text;
    notifyListeners();
    await Future<void>.delayed(measureTyping(text));
  }

  void finishTaskMessage() {
    _taskMessage = null;
    notifyListeners();
  }

  void clear() {
    _work = null;
    notifyListeners();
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
