import 'package:agent_orchestration/bridge/codecs/json_values.dart';

typedef ModelEncoder<Model> = JsonObject Function(Model model);

final class WireEncodedModel<Model> implements JsonEncodable {
  const WireEncodedModel({required this.model, required this.encodeModel});

  final Model model;
  final ModelEncoder<Model> encodeModel;

  @override
  JsonObject toJson() => encodeModel(model);
}
