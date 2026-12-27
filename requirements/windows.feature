Feature: Windows

  Rule: The user works in several windows of the app at once

    @ui
    Scenario: New Window opens a second window of the app
      Given the app is open in one window
      When the user chooses New Window in the menu
      Then the app is open in 2 windows
      And the new window shows the section "Tasks"

    @ui
    Scenario: Each window keeps its own page
      Given the app is open in one window
      And the user chooses New Window in the menu
      When the user opens the section "Projects" in the new window
      Then the new window shows the section "Projects"
      And the first window shows the section "Tasks"

    @ui
    Scenario: Closing a window leaves the others open
      Given the app is open in one window
      And the user chooses New Window in the menu
      When the user closes the new window
      Then only the first window stays open

    @ui
    Scenario Outline: The window of a task says why the task is gone
      Given a task is open in a window of its own
      When <event>
      Then the window of the task says "<words>"

      Examples:
        | event                                                | words                            |
        | another device deletes the task                      | This run was deleted             |
        | the user opens another workspace in the first window | This run is in another workspace |

    @ui
    Scenario: What the user sends to a task stays in the workspace of the task
      Given a task is open in a window of its own
      When the user sends it a picture and the message "Go on" while another workspace opens
      Then both are locked with the key of the workspace of the task
