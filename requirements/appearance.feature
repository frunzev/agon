Feature: Appearance

  Rule: The app is dark until the user chooses other colors

    @ui
    Scenario Outline: A new device shows dark colors
      Given the system uses the <mode> appearance
      And the user has chosen no colors
      When the user opens the app
      Then every section shows dark colors

      Examples:
        | mode  |
        | light |
        | dark  |

    @ui
    Scenario Outline: The app shows the colors the user chose
      Given the system uses the <mode> appearance
      When the user chooses "<choice>" in the settings
      Then every section shows <shown> colors
      And they are the same after the app is opened again

      Examples:
        | mode  | choice             | shown |
        | dark  | Light              | light |
        | light | Dark               | dark  |
        | light | Same as the device | light |
        | dark  | Same as the device | dark  |

    @ui
    Scenario Outline: The window title bars match the app
      Given the system uses the <mode> appearance
      When the user chooses "<choice>" in the settings
      Then the title bar of every window shows <shown> colors

      Examples:
        | mode  | choice | shown |
        | light | Dark   | dark  |
        | dark  | Light  | light |

    @ui
    Scenario: The app changes with the device while it is open
      Given the user chose "Same as the device"
      And the app is open and the system uses the light appearance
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

  Rule: The facts of an item are easy to scan

    @ui
    Scenario Outline: Facts stand in one panel, each on its own row
      Given <item> has several facts
      When the user opens it
      Then its facts are the rows of one panel
      And each row starts with the name of the fact
      And all values start at the same place, right of the names

      Examples:
        | item     |
        | a job    |
        | a skill  |
        | a rule   |
        | a runner |

    @ui
    Scenario: A narrow panel shows each name above its value
      Given the panel of facts is too narrow for names and values side by side
      When the user opens a skill
      Then each value stands under its name
      And no word of a value is cut in two

    @ui
    Scenario Outline: What an item is about stands above its facts
      Given <item> has the details "Run all tests and report what fails"
      When the user opens it
      Then the details are plain text above the facts
      And no fact is named "Details"

      Examples:
        | item   |
        | a job  |
        | a rule |

  Rule: What the pointer is over stands out

    @ui
    Scenario Outline: A row or menu entry is marked under the pointer
      Given the app is shown in the <appearance> appearance
      When the user moves the pointer over <entry>
      Then its background differs from the one around it

      Examples:
        | appearance | entry                  |
        | light      | a side menu entry      |
        | light      | an entry of a dropdown |
        | light      | a task                 |
        | dark       | a side menu entry      |
        | dark       | an entry of a dropdown |
        | dark       | a task                 |

    @ui
    Scenario: The selected entry still looks selected under the pointer
      Given "Tasks" is selected in the side menu
      When the user moves the pointer over "Tasks"
      Then "Tasks" keeps its selected color

  Rule: The app shows its logo wherever the system lists open apps

    @ui
    Scenario: The Dock of a Mac shows the logo of Agon
      Given the app is built for a Mac
      When the app opens
      Then it gives the Dock the logo of Agon
