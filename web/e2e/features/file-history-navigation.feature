Feature: Back and Forward return to the previously opened file

  Scenario: Back reopens the previous local file and Forward returns
    Given local files "a.poentaro" and "b.poentaro" are seeded for the URL param test
    And the app loads at the root URL
    When I open the file list and select "b"
    Then the file switcher trigger shows "b"
    When I go back in the browser
    Then the file switcher trigger shows "a"
    And the URL has the "file" param set to "a.poentaro"
    And the score preview shows "File A"
    When I go forward in the browser
    Then the file switcher trigger shows "b"
    And the URL has the "file" param set to "b.poentaro"
    And the score preview shows "File B"

  Scenario: Re-opening the open file adds no history entry
    Given local files "a.poentaro" and "b.poentaro" are seeded for the URL param test
    And the app loads at the root URL
    And I record the browser history length
    When I open the file list and select "a"
    Then the browser history length is unchanged

  Scenario: Back and Forward keep unsaved edits
    Given local files "a.poentaro" and "b.poentaro" are seeded for the URL param test
    And the app loads at the root URL
    When I open the file list and select "b"
    And I type "7 7 6 6" at the end of the editor
    And I go back in the browser
    Then the file switcher trigger shows "a"
    When I go forward in the browser
    Then the file switcher trigger shows "b"
    And the editor contains "7 7 6 6"

  Scenario: Back reopens the previous cloud file
    Given an account is signed in as "e2e-test-user@poentaro.test"
    And a cloud file named "history-first.poentaro" is seeded for the signed-in account with the text "title: First"
    And a cloud file named "history-second.poentaro" is seeded for the signed-in account with the text "title: Second"
    And the app loads with "history-first.poentaro" open
    Then the editor contains "title: First"
    And the URL has the "file" param set to "history-first.poentaro"
    When the user opens "history-second.poentaro" from the file list
    Then the editor contains "title: Second"
    When I go back in the browser
    Then the editor contains "title: First"
    And the URL has the "file" param set to "history-first.poentaro"
