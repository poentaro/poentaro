@smoke
Feature: The preview draws no invisible hit targets

  Background:
    Given the hit-targets score with four notes is open

  Scenario: A note has no hidden rects until it is lit
    Then the preview has no "note-click-target" element
    And the preview has no "playback-cursor-rect" element

  Scenario: Clicking a note still selects it
    When I click note 2 of the hit-targets score
    Then note 2 of the hit-targets score is drawn as selected
    And note 1 of the hit-targets score is not drawn as selected

  Scenario: Hovering a note shows the hover fill
    When I hover note 1 of the hit-targets score
    Then note 1 of the hit-targets score is drawn as hovered
    When I move the pointer off the preview
    Then no note is drawn as hovered
