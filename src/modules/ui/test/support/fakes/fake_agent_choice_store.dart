import 'package:agent_orchestration/shared/data/agent_choice_store.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';

final class FakeAgentChoiceStore implements AgentChoiceStore {
  AgentChoice? _choice;

  @override
  Future<AgentChoice?> readChoice() async => _choice;

  @override
  Future<void> saveChoice(AgentChoice choice) async {
    _choice = choice;
  }
}
