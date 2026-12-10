import { expect, test } from '@playwright/test';

test('démarre sans image avec les contrôles désactivés', async ({ page }) => {
  await page.goto('/');

  await expect(page).toHaveTitle(/Filtres d'image/);
  await expect(page.locator('.controls-filters button:disabled')).toHaveCount(
    5,
  );
  await expect(page.locator('#btn-download')).toBeDisabled();
  await expect(page.locator('#range-input')).toBeDisabled();
  await expect(page.locator('#filter-chain-empty')).toBeVisible();
  await expect(page.locator('.test.pass')).toHaveCount(5);
});
