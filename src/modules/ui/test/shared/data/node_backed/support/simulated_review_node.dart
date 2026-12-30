import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';

import 'simulated_node_replies.dart';

const String _listCommand = 'list_requirement_reviews';
const String _saveCommand = 'set_requirement_review';

final class SimulatedReviewNode {
  final Map<String, List<JsonObject>> _reviews = <String, List<JsonObject>>{};
  final Set<String> failingCommands = <String>{};

  String answer(String inputJson) {
    return answerSimulatedCommand(
      inputJson: inputJson,
      handlers: <String, SimulatedHandler>{
        _listCommand: _listReviews,
        _saveCommand: _saveReview,
      },
      failingCommands: failingCommands,
    );
  }

  void goOffline() {
    failingCommands.addAll(<String>{_listCommand, _saveCommand});
  }

  List<JsonObject> _listReviews(SimulatedCommand command) {
    return _reviews.putIfAbsent(
      command['project_id']! as String,
      () => <JsonObject>[],
    );
  }

  List<JsonObject> _saveReview(SimulatedCommand command) {
    final List<JsonObject> reviews = _listReviews(command);
    final JsonObject choice = command['choice']! as JsonObject;
    final bool isApproved = choice['approved']! as bool;
    reviews.removeWhere(
      (JsonObject review) =>
          review['repository_address'] == choice['repository_address'] &&
          review['feature'] == choice['feature'] &&
          review['scenario'] == choice['scenario'],
    );
    if (choice['importance'] != null || isApproved) {
      reviews.add(<String, Object?>{
        'repository_address': choice['repository_address'],
        'feature': choice['feature'],
        'scenario': choice['scenario'],
        'importance': choice['importance'],
        'approval': isApproved
            ? <String, Object?>{
                'approved_by': 'a person',
                'approved_at': simulatedMoment,
              }
            : null,
      });
    }
    return reviews;
  }
}
