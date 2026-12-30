Feature: Add project

  Rule: Agon can create, edit and delete anything in the app

    @ui
    Scenario: The user sees the new name of a project at once
      Given the project "api" exists
      When the user tells Agon "rename api to backend"
      Then the app opens the project "backend"

  Rule: Icons on the page of a project open its files and its requirements

    @ui
    Scenario Outline: The page shows an icon and not a word
      When the user opens the project "api"
      Then the page shows "<name>" only as an icon

      Examples:
        | name         |
        | Browse files |
        | Requirements |

    @ui
    Scenario: The icon of the files opens the files of the project
      When the user opens the project "api"
      And the user presses the icon "Browse files"
      Then the app opens the files of the project "api"

    @ui
    Scenario: The icon of the requirements opens those of the project
      When the user opens the project "api"
      And the user presses the icon "Requirements"
      Then the app opens the requirements of the project "api"
