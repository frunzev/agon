Feature: Create workspace

  Rule: Agon can create, edit and delete anything in the app

    @ui
    Scenario: The user sees the new name of the open workspace at once
      Given the workspaces "acme" and "home" exist
      And "acme" is open
      When the user tells Agon "rename acme to acme-inc"
      Then the app shows the workspace "acme-inc"

  Rule: The user changes the workspace by hand and creates one through Agon

    @ui
    Scenario: The user switches the workspace
      Given the workspaces "acme" and "personal" exist
      And the user wrote "hello" to Agon in "acme"
      When the user switches to the workspace "personal"
      Then the app shows the workspace "personal"

    @ui
    Scenario: The user switches the workspace above the projects on a phone
      Given the workspaces "acme" and "personal" exist
      And "acme" is open
      And the user opens the projects on a phone
      When the user switches to the workspace "personal"
      Then the workspace above the projects is "personal"

    @ui
    Scenario: The list of workspaces leads only to workspaces
      Given the workspaces "acme" and "personal" exist
      When the user opens the list of workspaces
      Then the list has only the buttons "Close" and "Create workspace"

    @ui
    Scenario: Closing the list of workspaces shows the page from before
      Given the user is in the section "Settings"
      And the user opens the list of workspaces
      When the user closes the list of workspaces
      Then the app opens the section "Settings"

    @ui
    Scenario: Creating a workspace starts in the message box of Agon
      Given the user opens the list of workspaces
      When the user presses "Create workspace"
      Then the message box of Agon holds "Create a workspace named"

  Rule: A phone opens every section without a tab of its own from More

    @ui
    Scenario: The user switches the workspace from More
      Given the app runs on a phone
      When the user opens "Switch workspace" from More
      And the user chooses the workspace "personal" in the list
      Then More says that the workspace "personal" is open
