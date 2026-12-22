import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';
import 'package:agent_orchestration/data/repository/requirement_review_repository.dart';
import 'package:agent_orchestration/presentation/problem_text.dart';
import 'package:agent_orchestration/screens/requirements/requirement_filters.dart';
import 'package:agent_orchestration/screens/requirements/requirement_list.dart';
import 'package:agent_orchestration/screens/requirements/requirement_row.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/screens/requirements/requirements_chat.dart';
import 'package:agent_orchestration/screens/requirements/requirements_source.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';

const String _refreshLabel = 'Refresh';
const String _searchHint = 'Search scenarios and steps';
const String _loadingText = 'Reading the requirements…';
const String _noRunnerTitle = 'No runner has this repo';
const String _noRunnerMessage =
    'Requirements are read from the repo through a runner. Start a runner '
    'that holds this repo, then refresh.';
const String _noRepositoryTitle = 'No repos yet';
const String _noRepositoryMessage =
    'Add a repo to this project to see its requirements.';
const String _allFeaturesLabel = 'All features';

typedef AgentMessageSending = Future<void> Function(String text);

class RequirementsBoard extends StatefulWidget {
  const RequirementsBoard({
    required this.project,
    required this.fileRepository,
    required this.requirementReviewRepository,
    required this.onSendToAgent,
    super.key,
  });

  final Project project;
  final FileRepository fileRepository;
  final RequirementReviewRepository requirementReviewRepository;
  final AgentMessageSending onSendToAgent;

  @override
  State<RequirementsBoard> createState() => _RequirementsBoardState();
}

class _RequirementsBoardState extends State<RequirementsBoard> {
  final TextEditingController _searchController = TextEditingController();
  String? _repositoryAddress;
  RequirementsLoad? _load;
  List<RequirementReview> _reviews = const <RequirementReview>[];
  String? _problem;
  RequirementFilters _filters = const RequirementFilters();
  final Set<RequirementKey> _openKeys = <RequirementKey>{};

  @override
  void initState() {
    super.initState();
    final List<Repository> repositories = widget.project.repositories;
    _repositoryAddress = repositories.isEmpty
        ? null
        : repositories.first.address;
    unawaited(_refresh());
  }

  @override
  void dispose() {
    _searchController.dispose();
    super.dispose();
  }

  Repository? _findRepository() {
    for (final Repository repository in widget.project.repositories) {
      if (repository.address == _repositoryAddress) {
        return repository;
      }
    }
    return null;
  }

  Future<void> _refresh() async {
    final Repository? repository = _findRepository();
    if (repository == null) {
      return;
    }
    setState(() {
      _load = null;
      _problem = null;
    });
    await _attempt(() async {
      final RequirementsLoad load = await loadRequirements(
        fileRepository: widget.fileRepository,
        projectId: widget.project.id,
        repository: repository,
      );
      final List<RequirementReview> reviews = await widget
          .requirementReviewRepository
          .listReviews(widget.project.id);
      if (mounted) {
        setState(() {
          _load = load;
          _reviews = reviews;
        });
      }
    });
  }

  Future<void> _attempt(Future<void> Function() action) async {
    try {
      await action();
    } on Object catch (problem) {
      final String? explanation = describeProblemForPeople(problem);
      if (explanation == null) {
        rethrow;
      }
      if (mounted) {
        setState(() => _problem = explanation);
      }
    }
  }

  Future<void> _changeReview(RequirementReviewChoice choice) {
    return _attempt(() async {
      final List<RequirementReview> reviews = await widget
          .requirementReviewRepository
          .saveReview(projectId: widget.project.id, choice: choice);
      if (mounted) {
        setState(() => _reviews = reviews);
      }
    });
  }

  Future<void> _sendToAgent(String text) {
    return _attempt(() => widget.onSendToAgent(text));
  }

  void _toggle(RequirementKey key) {
    setState(() {
      if (!_openKeys.remove(key)) {
        _openKeys.add(key);
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    final String? problem = _problem;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(
          children: <Widget>[
            if (widget.project.repositories.length > 1)
              Expanded(child: _buildRepositoryChoice())
            else
              const Spacer(),
            const SizedBox(width: AppSpacing.space2),
            AppButton.secondary(
              label: _refreshLabel,
              onPressed: () => unawaited(_refresh()),
            ),
          ],
        ),
        const SizedBox(height: AppSpacing.space3),
        if (problem != null)
          Padding(
            padding: const EdgeInsets.only(bottom: AppSpacing.space3),
            child: Text(problem, style: AppTextStyles.bodyMuted),
          ),
        _buildRequirements(),
      ],
    );
  }

  Widget _buildRepositoryChoice() {
    return SelectField<String?>(
      value: _repositoryAddress,
      entries: <SelectEntry<String?>>[
        for (final Repository repository in widget.project.repositories)
          SelectOption<String?>(
            value: repository.address,
            label: repository.address,
          ),
      ],
      onChanged: (String? address) {
        setState(() => _repositoryAddress = address);
        unawaited(_refresh());
      },
    );
  }

  Widget _buildRequirements() {
    if (widget.project.repositories.isEmpty) {
      return const EmptyState(
        title: _noRepositoryTitle,
        message: _noRepositoryMessage,
        action: null,
      );
    }
    final RequirementsLoad? load = _load;
    switch (load) {
      case null:
        return const Text(_loadingText, style: AppTextStyles.bodyMuted);
      case RequirementsWithoutRunner():
        return const EmptyState(
          title: _noRunnerTitle,
          message: _noRunnerMessage,
          action: null,
        );
      case LoadedRequirements():
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            _buildFilters(load),
            const SizedBox(height: AppSpacing.space3),
            RequirementList(
              load: load,
              reviews: _reviews,
              filters: _filters,
              openKeys: _openKeys,
              onToggle: _toggle,
              actions: RequirementRowActions(
                onReviewChanged: _changeReview,
                onAskAgent: (RequirementScenario scenario) =>
                    _sendToAgent(buildAskAgentMessage(scenario)),
                onDelete: (RequirementScenario scenario) =>
                    _sendToAgent(buildDeleteRequestMessage(scenario)),
              ),
            ),
          ],
        );
    }
  }

  Widget _buildFilters(LoadedRequirements load) {
    final List<Widget> selects = <Widget>[
      SelectField<String?>(
        value: _filters.feature,
        entries: <SelectEntry<String?>>[
          const SelectOption<String?>(value: null, label: _allFeaturesLabel),
          for (final String feature in load.features)
            SelectOption<String?>(value: feature, label: feature),
        ],
        onChanged: (String? feature) => setState(() {
          _filters = _copyFilters(feature: feature, clearFeature: true);
        }),
      ),
      _buildEnumFilter<ApprovalFilter>(
        value: _filters.approval,
        values: ApprovalFilter.values,
        label: (ApprovalFilter choice) => choice.label,
        onChanged: (ApprovalFilter approval) =>
            _filters = _copyFilters(approval: approval),
      ),
      _buildEnumFilter<ImportanceFilter>(
        value: _filters.importance,
        values: ImportanceFilter.values,
        label: (ImportanceFilter choice) => choice.label,
        onChanged: (ImportanceFilter importance) =>
            _filters = _copyFilters(importance: importance),
      ),
      _buildEnumFilter<CheckFilter>(
        value: _filters.check,
        values: CheckFilter.values,
        label: (CheckFilter choice) => choice.label,
        onChanged: (CheckFilter check) =>
            _filters = _copyFilters(check: check),
      ),
    ];
    final List<Widget> spacedSelects = <Widget>[];
    for (final Widget select in selects) {
      if (spacedSelects.isNotEmpty) {
        spacedSelects.add(const SizedBox(width: AppSpacing.space2));
      }
      spacedSelects.add(Expanded(child: select));
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        TextField(
          controller: _searchController,
          style: AppTextStyles.body,
          decoration: const InputDecoration(hintText: _searchHint),
          onChanged: (String search) => setState(() {
            _filters = _copyFilters(search: search);
          }),
        ),
        const SizedBox(height: AppSpacing.space2),
        Row(children: spacedSelects),
      ],
    );
  }

  Widget _buildEnumFilter<Choice>({
    required Choice value,
    required List<Choice> values,
    required String Function(Choice choice) label,
    required void Function(Choice choice) onChanged,
  }) {
    return SelectField<Choice>(
      value: value,
      entries: <SelectEntry<Choice>>[
        for (final Choice choice in values)
          SelectOption<Choice>(value: choice, label: label(choice)),
      ],
      onChanged: (Choice choice) => setState(() => onChanged(choice)),
    );
  }

  RequirementFilters _copyFilters({
    String? feature,
    bool clearFeature = false,
    ApprovalFilter? approval,
    ImportanceFilter? importance,
    CheckFilter? check,
    String? search,
  }) {
    return RequirementFilters(
      feature: clearFeature ? feature : _filters.feature,
      approval: approval ?? _filters.approval,
      importance: importance ?? _filters.importance,
      check: check ?? _filters.check,
      search: search ?? _filters.search,
    );
  }
}
