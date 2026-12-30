import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';

const String _repositoryAddressField = 'repository_address';
const String _featureField = 'feature';
const String _scenarioField = 'scenario';
const String _importanceField = 'importance';
const String _approvalField = 'approval';
const String _approvedField = 'approved';
const String _approvedByField = 'approved_by';
const String _approvedAtField = 'approved_at';

enum RequirementImportanceValue implements WireNamed {
  high('high'),
  medium('medium'),
  low('low');

  RequirementImportanceValue(this.wireName);

  @override
  final String wireName;

  static RequirementImportanceValue decode(Object? json) {
    return decodeWireName(values, json);
  }
}

final class RequirementApprovalValue implements JsonEncodable {
  const RequirementApprovalValue({
    required this.approvedBy,
    required this.approvedAt,
  });

  factory RequirementApprovalValue.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return RequirementApprovalValue(
      approvedBy: readField(fields, _approvedByField, decodeText),
      approvedAt: readField(fields, _approvedAtField, decodeMoment),
    );
  }

  final String approvedBy;
  final DateTime approvedAt;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      _approvedByField: approvedBy,
      _approvedAtField: encodeMoment(approvedAt),
    };
  }
}

final class RequirementReviewValue implements JsonEncodable {
  const RequirementReviewValue({
    required this.repositoryAddress,
    required this.feature,
    required this.scenario,
    required this.importance,
    required this.approval,
  });

  factory RequirementReviewValue.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return RequirementReviewValue(
      repositoryAddress: readField(
        fields,
        _repositoryAddressField,
        decodeText,
      ),
      feature: readField(fields, _featureField, decodeText),
      scenario: readField(fields, _scenarioField, decodeText),
      importance: readOptionalField(
        fields,
        _importanceField,
        RequirementImportanceValue.decode,
      ),
      approval: readOptionalField(
        fields,
        _approvalField,
        RequirementApprovalValue.fromJson,
      ),
    );
  }

  final String repositoryAddress;
  final String feature;
  final String scenario;
  final RequirementImportanceValue? importance;
  final RequirementApprovalValue? approval;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      _repositoryAddressField: repositoryAddress,
      _featureField: feature,
      _scenarioField: scenario,
      _importanceField: importance?.wireName,
      _approvalField: approval?.toJson(),
    };
  }
}

final class RequirementReviewChoiceValue implements JsonEncodable {
  const RequirementReviewChoiceValue({
    required this.repositoryAddress,
    required this.feature,
    required this.scenario,
    required this.importance,
    required this.approved,
  });

  factory RequirementReviewChoiceValue.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return RequirementReviewChoiceValue(
      repositoryAddress: readField(
        fields,
        _repositoryAddressField,
        decodeText,
      ),
      feature: readField(fields, _featureField, decodeText),
      scenario: readField(fields, _scenarioField, decodeText),
      importance: readOptionalField(
        fields,
        _importanceField,
        RequirementImportanceValue.decode,
      ),
      approved: readField(fields, _approvedField, decodeFlag),
    );
  }

  final String repositoryAddress;
  final String feature;
  final String scenario;
  final RequirementImportanceValue? importance;
  final bool approved;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      _repositoryAddressField: repositoryAddress,
      _featureField: feature,
      _scenarioField: scenario,
      _importanceField: importance?.wireName,
      _approvedField: approved,
    };
  }
}
