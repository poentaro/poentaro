Feature: Add notation marks from the editor toolbar

  Scenario: Add notation marks and a tempo change to selected music
    Given the single-measure melody-bass fixture is loaded
    When I precisely select "2 3" on the Melody line
    And I add "Add fermata" from the Marks menu
    Then the editor source contains "[Melody] 1 2^ 3^ 4"
    When I add "Add breath mark" from the Marks menu
    Then the editor source contains "[Melody] 1 2^ 3^ !breath 4"
    When I add "Add ritardando (rit.)" from the Marks menu
    Then the editor source contains "tempo=rit:80/4 bpm=100 key=C4 time=4/4"
    And the editor source still contains "[Bass] 5 6 7 1"
    And the score shows the "rit." marking
    When I press undo in the main editor
    Then the editor source contains "[Melody] 1 2^ 3^ !breath 4"
    And the score no longer shows the "rit." marking
