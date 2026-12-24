Feature: Appearance

  Rule: The app looks light or dark like the computer it runs on

    @ui
    Scenario Outline: The app follows the system's appearance
      Given the system uses the <mode> appearance
      When the user opens the app
      Then every section shows <mode> colors

      Examples:
        | mode  |
        | light |
        | dark  |

    @ui
    Scenario: The app changes with the system while it is open
      Given the app is open and the system uses the light appearance
      When the system changes to the dark appearance
      Then the open section shows dark colors
      And it stays the same section

  Rule: Text and controls are easy to read in both appearances

    @ui
    Scenario Outline: Text stands out from what is behind it
      Given the system uses the <mode> appearance
      When the app shows text on any of its backgrounds
      Then the contrast between them is at least 4.5 to 1

      Examples:
        | mode  |
        | light |
        | dark  |

    @ui
    Scenario: Every button that shows only an icon says what it does
      Given the user opens a task that an agent works on
      When the user points at a button that shows only an icon
      Then the app names what the button does
