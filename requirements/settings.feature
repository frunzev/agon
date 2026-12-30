Feature: Settings

  Rule: The user decides whether the app opens at login

    @ui
    Scenario: The app opens at login
      Given this computer runs tasks and the app does not open at login
      When the user switches start at login in the settings
      Then the app opens at login

    @ui
    Scenario: The app no longer opens at login
      Given this computer runs tasks and the app opens at login
      When the user switches start at login in the settings
      Then the app does not open at login

    @ui
    Scenario: A computer that runs no tasks has no such choice
      Given this computer runs no tasks
      When the user opens the settings of this computer
      Then the page does not offer start at login
