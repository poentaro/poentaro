Feature: Sequence jump toolbar

  Background:
    Given a source with a repeating sequence "A, B, B" is loaded

  Scenario: The Sequence picker lists one entry per resolved sequence entry, in playback order
    Then the sequence toolbar shows buttons "A, B⁠₁, B⁠₂" in order

  Scenario: Clicking the "A" entry enables playback from measure 1
    Then the play-from-current-measure button is disabled
    When I click the sequence toolbar button at index 0
    Then the Play menu offers "Play from current measure (Measure 1)"

  Scenario: Clicking the first "B" entry enables playback from measure 2
    When I click the sequence toolbar button at index 1
    Then the Play menu offers "Play from current measure (Measure 2)"

  Scenario: Picking the second "B" occurrence checks only that entry, not the first "B"
    When I click the sequence toolbar button at index 2
    Then sequence entry 2 is checked in the Sequence menu
    And sequence entry 1 is not checked in the Sequence menu

  Scenario: A repeated sequence entry can be selected from the mobile drawer
    When I open the Sequence drawer and select the last entry
    Then the sequence trigger shows "B⁠₂"
    And the Play menu offers "Play from current measure (Measure 2)"

  Scenario Outline: The Sequence picker keeps non-adjacent occurrences checked on <layout>
    When I use the Sequence checkboxes on <layout>
    Then the Sequence picker keeps only the first and last entries checked

    Examples:
      | layout  |
      | desktop |
      | mobile  |
