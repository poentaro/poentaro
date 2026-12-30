@smoke
Feature: Mobile workspace layout

  Background:
    Given a seeded score and a mobile viewport

  Scenario: Shows only the preview by default below the mobile breakpoint
    Then the editor pane is collapsed and the preview pane fills the mobile viewport

  Scenario: Score and file controls fit on one row
    Then the mobile header fits all controls on one row

  Scenario: Toggling swaps to the editor and hides the preview
    When I click the pane-divider toggle
    Then the editor pane is shown and the preview pane is collapsed
    When I click the pane-divider toggle again
    Then the editor pane is collapsed and the preview pane is shown again

  Scenario: The Export sheet scrolls on a short mobile viewport
    Given a short mobile viewport
    When I open the Export dropdown menu
    Then every export menu item can be scrolled into view

  Scenario: Only the score scrolls, never the page around the toolbars
    Given the mobile browser's 100vh is taller than its visible area
    When I scroll the page with the pointer over the toolbars
    Then the page itself does not scroll
    And the toolbars stay pinned at the top of the viewport

  Scenario: A section can be selected from the mobile drawer
    When I open the Sections drawer and select Verse
    Then the section trigger shows Verse

  Scenario: The Parts drawer stays open while changing settings
    Then the Parts drawer shows changes to visibility and solo

  Scenario Outline: A menu sheet closes by <action>
    Given a touchscreen
    When I open the Sections drawer
    And I close the Sections drawer by <action>
    Then the Sections drawer is closed and no section is selected

    Examples:
      | action                    |
      | pressing its Close button |
      | tapping outside it        |
      | swiping down on its rows  |

  Scenario: Swiping down closes a long menu sheet only from the top of its rows
    Given a touchscreen
    And a short mobile viewport
    When I open the Export dropdown menu
    And I swipe up on the Export sheet's rows
    Then the Export sheet's rows are scrolled down
    When I swipe down on the Export sheet's rows
    Then the Export sheet is still open and its rows have scrolled back up
    When the Export sheet's rows are at the top
    And I slowly drag the Export sheet's rows down
    Then the Export sheet is closed

  Scenario: Compact controls show a tooltip on hover and keyboard focus
    Then compact header controls show tooltips on hover and keyboard focus
