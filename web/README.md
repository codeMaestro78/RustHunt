# Workspace UI

Anonymous previews keep files, notes, and revealed hints in this browser and can be exported. If another tab or session edits the same preview, browser recovery copies are available under “Recover a preview draft.” Sign in with an email link opened in the same browser. From a preview, create an account workspace, then recover the copied local draft and explicitly save its files. Bookmark the private workspace link: there is no workspace listing API. Anyone using the same browser may see locally stored drafts, so use care on shared devices.

Account saves use the loaded revision as a compare-and-swap base. If the revision changed, compare the latest overlay with your local files, merge manually, acknowledge the merge, and save again. Local recovery copies are retained separately across refreshes and tabs; choose one under “Recover a local draft” and export before switching if browser storage is unavailable. Only files are stored in the account; notes and hints remain local. Export local account drafts before signing out, which clears them from this browser. Close other workspace tabs first. Preview drafts are unaffected. Account workspaces require their exact pinned challenge version to be available in the deployment; if it is missing, the UI offers an export instead of substituting a newer starter. Starter output is a recording, not execution of edits.

To run the isolated mocked frontend tests and selected existing workspace tests from `web/`:

```sh
npx playwright test -c playwright.account-ui.config.ts -g 'preview edits from different tabs|account save|conflict and recovery|email link|creates a pinned workspace|journal notes|creates, saves, and exports'
```

This test configuration uses its own Next output and Playwright results under `test-results/` and does not contact production services.
