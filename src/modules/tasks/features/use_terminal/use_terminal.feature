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
    Scenario: Terminals on two runners stay separate
      Given the runners "office-pc" and "home-pc" are paired
      And "office-pc" and "home-pc" let other devices open their terminals
      When the user opens a terminal on "office-pc" and on "home-pc"
      And the user types "hostname" in both terminals
      Then the terminal of "office-pc" shows "office-pc"
      And the terminal of "home-pc" shows "home-pc"

    @server
    Scenario: A runner cannot open a terminal on another runner
      Given the runners "office-pc" and "home-pc" are paired
      And "home-pc" lets other devices open its terminal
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

  Rule: A command runs only with all its letters

    @ui
    Scenario: Enter waits for the letters typed before it
      Given the runner "office-pc" is online
      And the user opens a terminal from the page of "office-pc"
      When the user types "rm -r build/old" and Enter on a busy Linux computer
      Then the terminal of "office-pc" gets "rm -r build/old" before Enter

  Rule: Other devices open the terminal of a computer only after the user allows it there

    @runner
    Scenario: A computer opens no terminal for other devices at first
      Given the runner "office-pc" is paired
      When the user asks for a terminal on "office-pc"
      Then the user is told "that computer's settings let no other device open a terminal"

    @runner
    Scenario: The terminals of other devices close when the user no longer allows them
      Given the runner "office-pc" is paired
      And "office-pc" lets other devices open its terminal
      When the user opens a terminal on "office-pc"
      And "office-pc" no longer lets other devices open its terminal
      Then the terminal of "office-pc" closes

  Rule: A terminal stays open only while the app server confirms the client

    @runner
    Scenario: A terminal closes when the app server stays out of reach
      Given the runner "office-pc" is paired
      And "office-pc" lets other devices open its terminal
      When the user opens a terminal on "office-pc"
      And the app server stays out of reach for longer than a minute
      Then the terminal of "office-pc" closes

    @runner
    Scenario: A terminal stays open when another device is revoked
      Given the runners "office-pc" and "build-box" are paired
      And "office-pc" lets other devices open its terminal
      When the user opens a terminal on "office-pc"
      And the user revokes "build-box" and waits a moment
      And the user types "echo still here"
      Then the terminal shows "still here"

  Rule: A user can open a task's terminal beside the task in the same window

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

  Rule: A task's terminal opens only where the task works

    @runner
    Scenario: A task in the sandbox opens no terminal while the sandbox does not answer
      Given the task "Fix login" works "In the sandbox" on the runner "office-pc"
      And the sandbox on "office-pc" stopped answering
      When the user asks for the terminal of the task "Fix login"
      Then the user is told "the sandbox does not answer, so try again in a moment"

    @runner
    Scenario: A task that worked in the sandbox opens no terminal on the computer itself
      Given the task "Fix login" works "In the sandbox" on the runner "office-pc"
      And the runner "office-pc" now runs agents only "On this computer"
      When the user asks for the terminal of the task "Fix login"
      Then the user is told "a task in the sandbox opens a terminal only while its agent runs"

    @runner
    Scenario: A task on the computer itself opens its terminal without the sandbox
      Given the task "Fix login" works "On this computer" on the runner "office-pc"
      And the sandbox on "office-pc" stopped answering
      When the user opens a terminal from the task "Fix login"
      And the user types "pwd"
      Then the terminal shows the folder of "Fix login" on "office-pc"

  Rule: A task's terminal reaches no more than the agent of the task

    @runner
    Scenario: A task's terminal cannot read the home folder of the computer
      Given the task "Fix login" works "On this computer" on the runner "office-pc"
      And the home folder of "office-pc" holds the file "diary.txt" with "secret plans"
      When the user opens a terminal from the task "Fix login"
      And the user types "cat ~/diary.txt || echo no access"
      Then the terminal shows "no access"

    @runner
    Scenario: The terminal of the computer itself reads its home folder
      Given the runner "office-pc" is paired
      And "office-pc" lets other devices open its terminal
      And the home folder of "office-pc" holds the file "diary.txt" with "secret plans"
      When the user opens a terminal on "office-pc"
      And the user types "cat ~/diary.txt"
      Then the terminal shows "secret plans"
