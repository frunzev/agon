Feature: Terminal

  Rule: A user can open a terminal on any paired runner

    @ui
    Scenario: The page of a runner opens its terminal
      Given the runner "office-pc" is online
      When the user opens a terminal from the page of "office-pc"
      Then the terminal of "office-pc" shows on its own page

    @ui
    Scenario: The user closes a terminal
      Given the terminal of "Fix login" is open beside the chat
      When the user presses "Close terminal"
      Then the terminal closes
      And the chat of "Fix login" stays open

    @runner
    Scenario: Commands typed in a runner's terminal run on that runner
      Given the runner "office-pc" is paired
      When the user opens a terminal on "office-pc"
      And the user types "hostname"
      Then the terminal shows "office-pc"

    @runner
    Scenario: Terminals on two runners stay separate
      Given the runners "office-pc" and "home-pc" are paired
      When the user opens a terminal on "office-pc" and on "home-pc"
      And the user types "hostname" in both terminals
      Then the terminal of "office-pc" shows "office-pc"
      And the terminal of "home-pc" shows "home-pc"

    @server
    Scenario: A runner cannot open a terminal on another runner
      Given the runners "office-pc" and "home-pc" are paired
      When "office-pc" asks to open a terminal on "home-pc"
      Then the request is refused

    @ui
    Scenario: Every runner offers a terminal in the app
      Given the runners "office-pc" and "home-pc" are paired
      When the user opens the runners screen
      Then "office-pc" and "home-pc" each offer "Open terminal"

    @ui
    Scenario: An offline runner offers no terminal
      Given the runner "office-pc" stopped answering
      When the user opens the runners screen
      Then "office-pc" does not offer "Open terminal"

    @ui
    Scenario: The user picks the machine for a new terminal
      Given the runners "office-pc" and "home-pc" are online
      When the user starts a new terminal
      Then the app asks to choose "office-pc" or "home-pc"
      And choosing "home-pc" opens a terminal on "home-pc"

  Rule: A user can open a task's terminal beside the task in the same window

    @runner
    Scenario: A task's terminal opens in the task's folder on its runner
      Given the task "Fix login" runs on the runner "office-pc"
      When the user opens a terminal from the task "Fix login"
      And the user types "pwd"
      Then the terminal shows the folder of "Fix login" on "office-pc"

    @ui
    Scenario: A task's terminal opens as a side panel of the same window
      Given the app shows the task "Fix login"
      When the user opens a terminal from the task "Fix login"
      Then the terminal opens in a side panel of the same window
      And the rest of the window still shows the task "Fix login"

    @ui
    Scenario Outline: The user puts the terminal panel on either side
      Given the terminal of "Fix login" is open in a side panel
      When the user moves the panel to the <side>
      Then the terminal shows on the <side> part of the window

      Examples:
        | side  |
        | left  |
        | right |
