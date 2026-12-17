Feature: Play All follows the sequence order

  Scenario: Play All requests every sequence entry, not the written measure range
    Given a "B, A, B" sequence score is loaded with worker requests recorded
    And the Play All button becomes enabled once the soundfont loads
    When I click the Play All button
    Then the Play All audio request spans sequence entries 0 through 2

  Scenario: Expanded View highlights only the occurrence playing in a repeated sequence
    Given an "A, B, A" score is open in Expanded View
    And the Play All button becomes enabled once the soundfont loads
    When I click the Play All button
    Then the playback cursor highlights only the first A, then only the repeated A

  Scenario Outline: Clicking a repeated section label selects and plays only that occurrence
    Given an "A, B, A" score is open in Expanded View
    And the Play All button becomes enabled once the soundfont loads
    When I click occurrence <occurrence> of the A section label
    Then only occurrence <occurrence> of section A is selected
    When I click Play Selection
    Then only occurrence <occurrence> of section A has the playback cursor

    Examples:
      | occurrence |
      | 1          |
      | 2          |

  Scenario Outline: A <target> clicked in occurrence <occurrence> of a repeated section plays that occurrence
    Given an "A, B, A" score is open in Expanded View
    And the Play All button becomes enabled once the soundfont loads
    When I click the <target> in occurrence <occurrence> of section A
    And I click Play Selection
    Then only occurrence <occurrence> of section A has the playback cursor

    Examples:
      | target     | occurrence |
      | note       | 1          |
      | note       | 2          |
      | bar number | 1          |
      | bar number | 2          |
