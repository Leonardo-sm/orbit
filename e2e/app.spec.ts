import { expect, test } from '@playwright/test';

test('shows the application shell', async ({ page }) => {
  await page.goto('/');

  await expect(
    page.getByRole('heading', { name: 'Dê uma órbita ao que importa construir.' }),
  ).toBeVisible();
  await expect(page.getByRole('navigation', { name: 'Navegação principal' })).toBeVisible();
  await expect(page.getByRole('link', { name: 'Nova iniciativa' })).toBeVisible();
});

test('opens chat and makes unavailable areas explicit', async ({ page }) => {
  await page.goto('/');

  await page.getByRole('button', { name: 'Abrir chat livre' }).click();
  await expect(page.getByRole('heading', { name: 'Chat livre' })).toBeVisible();

  await page.getByRole('link', { name: 'Jira' }).click();
  await expect(page.getByText('A integração Jira entra após a primeira alpha.')).toBeVisible();

  await page.getByRole('link', { name: 'Configurações' }).click();
  await expect(
    page.getByText(
      'As configurações de runtime e integrações serão disponibilizadas após o chat livre.',
    ),
  ).toBeVisible();
});
