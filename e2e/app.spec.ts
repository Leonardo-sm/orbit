import { expect, test } from '@playwright/test';

test('shows the application shell', async ({ page }) => {
  await page.goto('/');

  await expect(page.getByRole('heading', { name: 'O que vamos colocar em órbita?' })).toBeVisible();
  await expect(page.getByRole('navigation', { name: 'Navegação principal' })).toBeVisible();
  await expect(page.getByRole('link', { name: 'Workspace' })).toBeVisible();
  await expect(page.getByRole('link', { name: 'Iniciativas' })).toHaveCount(0);
  await expect(page.getByRole('link', { name: 'Projetos' })).toHaveCount(0);
  await expect(page.getByRole('link', { name: 'Jira' })).toHaveCount(0);
  const shellBounds = await page.locator('main').boundingBox();
  expect(shellBounds).toEqual({ x: 0, y: 0, width: 1280, height: 720 });
  const pageScroll = await page.evaluate(() => ({
    clientHeight: document.scrollingElement?.clientHeight ?? 0,
    scrollHeight: document.scrollingElement?.scrollHeight ?? 0,
  }));
  expect(pageScroll.scrollHeight).toBeLessThanOrEqual(pageScroll.clientHeight);
});

test('shows chat on home and makes unavailable areas explicit', async ({ page }) => {
  await page.goto('/');

  await expect(page.getByRole('region', { name: 'Início e chat' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Nova conversa' })).toBeVisible();

  await page.getByRole('link', { name: 'Configurações' }).click();
  await expect(
    page.getByText(
      'As configurações de runtime e integrações serão disponibilizadas após o chat livre.',
    ),
  ).toBeVisible();
});

test('switches between Chat and Code as modes of the same workspace', async ({ page }) => {
  await page.goto('/');

  await expect(page.getByRole('button', { name: 'Chat' })).toHaveAttribute('aria-pressed', 'true');
  await page.getByRole('button', { name: 'Code' }).click();
  await expect(page).toHaveURL(/\/code$/);
  await expect(
    page.getByRole('heading', { name: 'Converse com o código no contexto certo' }),
  ).toBeVisible();
  await expect(page.getByRole('link', { name: 'Workspace' })).toHaveAttribute(
    'aria-current',
    'page',
  );

  await page.getByRole('button', { name: 'Chat' }).click();
  await expect(page).toHaveURL(/\/$/);
  await expect(page.getByRole('heading', { name: 'O que vamos colocar em órbita?' })).toBeVisible();
});
