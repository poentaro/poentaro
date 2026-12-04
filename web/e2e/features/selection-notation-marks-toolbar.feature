Feature: Add notation marks from the editor toolbar

  Scenario: Add notation marks and a tempo change to selected music
    Given the single-measure melody-bass fixture is loaded
    Then the "Toggle fermata" editor toolbar button is disabled
    When I precisely select "2 3" on the Melody line
    And I click the "Toggle fermata" editor toolbar button
    Then the editor source contains "[Melody] 1 2^ 3^ 4"
    When I click the "Toggle breath mark" editor toolbar button
    Then the editor source contains "[Melody] 1 2^ 3^ !breath 4"
    When I click the "Toggle ritardando (rit.)" editor toolbar button
    Then the editor source contains "tempo=rit:80/4 bpm=100 key=C4 time=4/4"
    And the editor source still contains "[Bass] 5 6 7 1"
    And the score shows the "rit." marking
    When I press undo in the main editor
    Then the editor source contains "[Melody] 1 2^ 3^ !breath 4"
    And the score no longer shows the "rit." marking
    When I precisely select "!breath 4" on the Melody line
    And I click the "Toggle accent" editor toolbar button
    Then the editor source contains "!breath 4>"
    When I click the "Toggle accelerando (accel.)" editor toolbar button
    Then the editor source contains "tempo=accel:120/4 bpm=100 key=C4 time=4/4"
    When I click the "Toggle accelerando (accel.)" editor toolbar button
    Then the score no longer shows the "accel." marking
    When I click the "Toggle accent" editor toolbar button
    Then the editor source contains "!breath 4"
    When I press undo in the main editor
    Then the editor source contains "!breath 4>"

  Scenario: Toggle crescendo and diminuendo across a selected phrase
    Given the single-measure melody-bass fixture is loaded
    When I precisely select "2 3" on the Melody line
    And I click the "Toggle crescendo" editor toolbar button
    Then the editor source contains "[Melody] 1 !< 2 3 !end 4"
    And the editor source still contains "[Bass] 5 6 7 1"
    When I press undo in the main editor
    Then the editor source contains "[Melody] 1 2 3 4"
    When I precisely select "2 3" on the Melody line
    And I click the "Toggle diminuendo" editor toolbar button
    Then the editor source contains "[Melody] 1 !> 2 3 !end 4"
    When I click the "Toggle diminuendo" editor toolbar button
    Then the editor source contains "[Melody] 1 2 3 4"

  Scenario: Toggle fermata, breath mark and ritardando without reselecting notes
    Given the single-measure melody-bass fixture is loaded
    When I precisely select "2 3" on the Melody line
    And I click the "Toggle fermata" editor toolbar button
    Then the editor source contains "[Melody] 1 2^ 3^ 4"
    When I click the "Toggle fermata" editor toolbar button
    Then the editor source contains "[Melody] 1 2 3 4"
    When I click the "Toggle breath mark" editor toolbar button
    Then the editor source contains "[Melody] 1 2 3 !breath 4"
    When I click the "Toggle breath mark" editor toolbar button
    Then the editor source contains "[Melody] 1 2 3 4"
    When I click the "Toggle ritardando (rit.)" editor toolbar button
    Then the score shows the "rit." marking
    When I click the "Toggle ritardando (rit.)" editor toolbar button
    Then the score no longer shows the "rit." marking
