Feature: Asset loading banner

  Scenario: Shows one progress bar until all assets are ready
    Given delayed asset loading routes for soundfont, fonts, and wasm
    When the app loads with delayed asset routes
    Then one combined asset progress bar is visible
    And the asset loading banner disappears once all assets finish loading
    And the Monaco editor view-lines become visible

  Scenario: Shows an error state when an asset fails to load
    Given the soundfont asset route is aborted
    When the app loads with the soundfont route aborted
    Then the combined asset banner identifies the soundfont error
