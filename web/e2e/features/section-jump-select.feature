Feature: Section jump select

  Background:
    Given a two-section source with sections "A" and "B" is loaded

  Scenario: Clicking section A button focuses the editor
    When I click the section jump button labeled "A"
    Then the Monaco editor gains focus

  Scenario: Clicking section A button selects measures 0-1
    When I click the section jump button labeled "A"
    Then the section jump selected measure range is "0-1"

  Scenario: Clicking section B button selects measures 2-3
    When I click the section jump button labeled "B"
    Then the section jump selected measure range is "2-3"

  Scenario: Clicking section A button highlights lines 6-9 in the Monaco editor
    When I click the section jump button labeled "A"
    Then the section jump selected measure range is "0-1"
    And the section jump Monaco selection spans lines 6 to 9

  Scenario: Clicking section B button highlights lines 11-14 in the Monaco editor
    When I click the section jump button labeled "B"
    Then the section jump selected measure range is "2-3"
    And the section jump Monaco selection spans lines 11 to 14

  Scenario: Clicking section A label in the SVG preview highlights lines 6-9 in the Monaco editor
    When I click the section label "A" in the SVG preview
    Then the section jump selected measure range is "0-1"
    And the section jump Monaco selection spans lines 6 to 9

  Scenario: Clicking section B label in the SVG preview highlights lines 11-14 in the Monaco editor
    When I click the section label "B" in the SVG preview
    Then the section jump selected measure range is "2-3"
    And the section jump Monaco selection spans lines 11 to 14
    And the preview section label "B" is selected

  Scenario: Clicking a bar line then a section label in the SVG preview still jumps to that section
    When I click a bar line in the SVG preview
    And I click the section label "B" in the SVG preview
    Then the section jump selected measure range is "2-3"
    And the section jump Monaco selection spans lines 11 to 14

  Scenario: Clicking a section label replaces a committed note range in the SVG preview
    When I click-and-click select the note at index 0 then the note at index 4
    Then the notes at index 0, 1, 2, 3 and 4 are all range-selected
    When I click the section label "B" in the SVG preview
    Then the section jump selected measure range is "2-3"
    And the section jump Monaco selection spans lines 11 to 14
    And only the eight notes in section B are range-selected

  Scenario: Clicking a section label replaces a recommitted selection in the SVG preview
    When I click-and-click select the note at index 0 then the note at index 0
    And I click the section label "B" in the SVG preview
    Then the section jump selected measure range is "2-3"
    And the section jump Monaco selection spans lines 11 to 14
    And only the eight notes in section B are range-selected
