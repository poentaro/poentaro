Feature: Shared preview app header on a mobile viewport

  Scenario: App header stays on one row when viewing a shared score on a mobile viewport
    Given local storage is cleared on a mobile viewport
    When I open the share URL for "shared-mobile-test.poentaro" on the mobile viewport
    Then the shared preview banner is visible, as seen in shared preview mobile
    And the app header fits on one row
