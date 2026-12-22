Feature: Bass tab notation view

  Background:
    Given a bass line is loaded for the bass tab notation view

  Scenario: Switching the preview to Bass tab replaces degree numbers with frets
    When I switch the preview notation to "bass-tab"
    Then the preview's note heads read "0, 0, 0, 0, 2, 1, 0"
    And the first 4 note heads climb one string at a time
    And the preview flags the unplayable note heads "-12"
    When I switch the preview notation to "numbered"
    Then the preview's note heads read "1, 4, ♭7, ♭3, 5, ♯4, 1, 1"

  Scenario: Exporting a PDF from the Bass tab view writes frets
    When I export "PDF" from the preview, keeping it as the numbered PDF
    And I switch the preview notation to "bass-tab"
    And I export "PDF" from the preview, keeping it as the bass-tab PDF
    Then the bass-tab PDF differs from the numbered PDF
