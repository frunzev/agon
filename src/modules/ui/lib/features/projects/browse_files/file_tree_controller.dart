import 'dart:async';

import 'package:agent_orchestration/features/projects/browse_files/repository_file_paths.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/data/repository/file_repository.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:flutter/foundation.dart';

final class FileTreeController extends ChangeNotifier {
  FileTreeController({
    required this.fileRepository,
    required this.location,
    List<String> openFolders = const <String>[],
  }) : _expandedFolders = openFolders.toSet();

  final FileRepository fileRepository;
  final RepositoryBranchLocation location;
  final Map<String, List<RepositoryEntry>> _folderEntries =
      <String, List<RepositoryEntry>>{};
  final Map<String, Future<void>> _pendingLoads = <String, Future<void>>{};
  final Set<String> _upToDateFolders = <String>{};
  final Set<String> _expandedFolders;
  String? _problem;
  bool _isDisposed = false;

  String? get problem => _problem;

  List<String> get openFolders => _expandedFolders.toList();

  List<RepositoryEntry>? entriesOf(String folder) => _folderEntries[folder];

  bool isExpanded(String folder) => _expandedFolders.contains(folder);

  Future<void> revealFolders(List<String> folders) async {
    for (final String folder in folders) {
      if (_isDisposed) {
        return;
      }
      await _expandFolder(folder);
    }
  }

  Future<void> refreshOpenFolders() {
    _upToDateFolders.clear();
    return _bringUpToDate(repositoryRootFolder);
  }

  Future<void> toggleFolder(String folder) async {
    if (_expandedFolders.remove(folder)) {
      notifyListeners();
      return;
    }
    await _expandFolder(folder);
  }

  Future<void> _expandFolder(String folder) {
    _expandedFolders.add(folder);
    notifyListeners();
    return _bringUpToDate(folder);
  }

  Future<void> _bringUpToDate(String folder) async {
    if (_isDisposed) {
      return;
    }
    if (!_upToDateFolders.contains(folder)) {
      await _loadFolderOnce(folder);
    }
    if (!_upToDateFolders.contains(folder)) {
      return;
    }

    for (final RepositoryEntry entry in _folderEntries[folder]!) {
      final String path = joinRepositoryPath(folder, entry.name);
      final bool isOpenFolder =
          entry.kind == RepositoryEntryKind.folder && isExpanded(path);
      if (isOpenFolder) {
        await _bringUpToDate(path);
      }
    }
  }

  Future<void> _loadFolderOnce(String folder) {
    return _pendingLoads.putIfAbsent(
      folder,
      () => _loadFolder(folder).whenComplete(() {
        unawaited(_pendingLoads.remove(folder));
      }),
    );
  }

  Future<void> _loadFolder(String folder) async {
    try {
      _folderEntries[folder] = await fileRepository.listFolder(
        location: location,
        folder: folder,
      );
      _upToDateFolders.add(folder);
      _problem = null;
    } on Object catch (problem) {
      final String? explanation = describeProblemForPeople(problem);
      if (explanation == null) {
        rethrow;
      }
      if (!_folderEntries.containsKey(folder)) {
        _expandedFolders.remove(folder);
      }
      _problem = explanation;
    }
    if (!_isDisposed) {
      notifyListeners();
    }
  }

  @override
  void dispose() {
    _isDisposed = true;
    super.dispose();
  }
}
