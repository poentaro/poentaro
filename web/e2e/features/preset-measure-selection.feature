Feature: Measure selection under a resting-part preset

  Scenario: Selecting a measure in the editor highlights its notes and lyrics under the active preset
    Given a score with lyrics follows a resting melody measure
    When I show resting parts with the preset and select the sung measure in the editor
    Then exactly 8 notes are range-selected via the note click target
    And 4 lyric syllables in total are range-selected
