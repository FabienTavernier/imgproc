import { resolve } from 'node:path';
import { expect, test } from '@playwright/test';

async function upload_pattern_image(page) {
  const pngBytes = await page.evaluate(async () => {
    const image = document.createElement('canvas');
    image.width = 8;
    image.height = 8;

    const context = image.getContext('2d');
    if (!context) {
      throw new Error('Impossible de créer le contexte canvas du test.');
    }

    const pixels = context.createImageData(image.width, image.height);
    for (let y = 0; y < image.height; y += 1) {
      for (let x = 0; x < image.width; x += 1) {
        const offset = (y * image.width + x) * 4;
        pixels.data[offset] = x < 4 ? 0 : 255;
        pixels.data[offset + 1] = y < 4 ? 0 : 255;
        pixels.data[offset + 2] = (x + y) % 2 === 0 ? 255 : 0;
        pixels.data[offset + 3] = 255;
      }
    }
    context.putImageData(pixels, 0, 0);

    const blob = await new Promise((resolve) =>
      image.toBlob(resolve, 'image/png'),
    );
    if (!blob) {
      throw new Error('Impossible de créer le PNG du test.');
    }

    return Array.from(new Uint8Array(await blob.arrayBuffer()));
  });

  await page.locator('#file-input').setInputFiles({
    name: 'pattern.png',
    mimeType: 'image/png',
    buffer: Buffer.from(pngBytes),
  });
  await expect(page.locator('.controls-filters button:enabled')).toHaveCount(5);
}

async function download_filename(page) {
  const downloadPromise = page.waitForEvent('download');
  await page.locator('#btn-download').click();
  return (await downloadPromise).suggestedFilename();
}

test('démarre sans image avec les contrôles désactivés', async ({ page }) => {
  await page.goto('/');

  await expect(page).toHaveTitle(/Filtres d'image/);
  await expect(page.locator('.controls-filters button:disabled')).toHaveCount(
    5,
  );
  await expect(page.locator('#btn-download')).toBeDisabled();
  await expect(page.locator('#range-input')).toBeDisabled();
  await expect(page.locator('#filter-chain-empty')).toBeVisible();
  await expect(page.locator('.test.pass')).toHaveCount(6);
});

test('reste accessible hors ligne après sa première visite', async ({
  page,
  context,
}) => {
  await page.goto('/');

  await expect(page.locator('link[rel="manifest"]')).toHaveAttribute(
    'href',
    './manifest.webmanifest',
  );
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
  });
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null);

  await context.setOffline(true);
  await page.reload();

  await expect(page.locator('.test.pass')).toHaveCount(6);
  await expect(page.locator('h1')).toContainText('imgproc');
});

test('signale un fichier qui n’est pas une image', async ({ page }) => {
  await page.goto('/');
  await page
    .locator('#file-input')
    .setInputFiles(resolve('input/no_image.txt'));

  await expect(page.locator('#image-error')).toBeVisible();
  await expect(page.locator('#image-error')).toHaveText(
    "Le fichier sélectionné n'est pas une image.",
  );
  await expect(page.locator('#file-input')).toHaveClass(/is-invalid/);
  await expect(page.locator('.controls-filters button:disabled')).toHaveCount(
    5,
  );
  await expect(page.locator('#btn-download')).toBeDisabled();
});

test('signale une image illisible', async ({ page }) => {
  await page.goto('/');
  await page
    .locator('#file-input')
    .setInputFiles(resolve('input/no_image.jpg'));

  await expect(page.locator('#image-error')).toBeVisible();
  await expect(page.locator('#image-error')).toHaveText(
    'Impossible de charger cette image. Vérifiez que le fichier est valide.',
  );
  await expect(page.locator('#file-input')).toHaveClass(/is-invalid/);
  await expect(page.locator('.controls-filters button:disabled')).toHaveCount(
    5,
  );
  await expect(page.locator('#btn-download')).toBeDisabled();
});

test('active les contrôles et réinitialise la chaîne après chargement', async ({
  page,
}) => {
  await page.goto('/');
  await upload_pattern_image(page);

  await expect(page.locator('#btn-download')).toBeDisabled();
  await expect(page.locator('#range-input')).toBeDisabled();
  await expect(page.locator('#filter-chain li')).toHaveCount(0);

  await page.locator('button[data-filter="sobel"]').click();
  await expect(page.locator('#filter-chain li')).toHaveCount(1);
  await expect(page.locator('#btn-download')).toBeEnabled();

  await upload_pattern_image(page);
  await expect(page.locator('#filter-chain li')).toHaveCount(0);
  await expect(page.locator('#filter-chain-empty')).toBeVisible();
  await expect(page.locator('#range-input')).toBeDisabled();
  await expect(page.locator('#btn-download')).toBeDisabled();
});

test('ajoute les filtres et restaure le paramètre de l’étape sélectionnée', async ({
  page,
}) => {
  await page.goto('/');
  await upload_pattern_image(page);

  await page.locator('button[data-filter="sobel"]').click();
  const slider = page.locator('#range-input');
  await expect(slider).toHaveValue('40');
  await slider.press('End');
  await expect(slider).toHaveValue('255');

  await page.locator('button[data-filter="blur"]').click();
  await expect(slider).toHaveValue('20');
  await slider.press('End');
  await expect(slider).toHaveValue('30');

  const steps = page.locator('#filter-chain .filter-step-select');
  await expect(steps).toHaveCount(2);
  await expect(steps.nth(0)).toHaveText(/1\. Sobel.*255/);
  await expect(steps.nth(1)).toHaveText(/2\. Flou.*30/);

  await steps.nth(0).click();
  await expect(slider).toHaveValue('255');
  await expect(
    page.locator('#filter-chain .filter-step-select[aria-pressed="true"]'),
  ).toContainText('Sobel');

  await steps.nth(1).click();
  await expect(slider).toHaveValue('30');

  await page.locator('button[data-filter="invert"]').click();
  await expect(slider).toBeDisabled();
  await expect(page.locator('label[for="range-input"]')).toHaveText(
    'Pas de paramètre disponible',
  );
});

test('réordonne, désactive et supprime les étapes sans perdre la sélection', async ({
  page,
}) => {
  await page.goto('/');
  await upload_pattern_image(page);

  for (const filter of ['gray', 'invert', 'sobel']) {
    await page.locator(`button[data-filter="${filter}"]`).click();
  }

  const steps = page.locator('#filter-chain .filter-step-select');
  const moveUp = page.locator('.filter-step-up');
  const moveDown = page.locator('.filter-step-down');
  await expect(moveUp.first()).toBeDisabled();
  await expect(moveDown.last()).toBeDisabled();

  await moveUp.nth(1).click();
  await expect(steps).toHaveText([
    '1. Inversion',
    '2. Niveau de gris',
    /3\. Sobel.*40/,
  ]);
  await expect(
    page.locator('.filter-step-select[aria-pressed="true"]'),
  ).toContainText('Sobel');

  await moveDown.first().click();
  await expect(steps).toHaveText([
    '1. Niveau de gris',
    '2. Inversion',
    /3\. Sobel.*40/,
  ]);

  await page.locator('.filter-step-toggle').first().click();
  await expect(page.locator('.filter-step').first()).toHaveClass(/is-disabled/);
  await expect(page.locator('.filter-step-toggle').first()).toHaveText(
    'Activer',
  );

  await page.locator('.filter-step-remove').last().click();
  await expect(
    page.locator('.filter-step-select[aria-pressed="true"]'),
  ).toContainText('Inversion');
  await expect(page.locator('#range-input')).toBeDisabled();

  await page.locator('.filter-step-remove').last().click();
  await page.locator('.filter-step-remove').click();
  await expect(page.locator('#filter-chain li')).toHaveCount(0);
  await expect(
    page.locator('.filter-step-select[aria-pressed="true"]'),
  ).toHaveCount(0);
  await expect(page.locator('#range-input')).toBeDisabled();
});

test('nomme l’export selon les filtres de la chaîne', async ({ page }) => {
  await page.goto('/');
  await upload_pattern_image(page);

  const original = await page
    .locator('#canvas')
    .evaluate((canvas) => canvas.toDataURL());
  await page.locator('button[data-filter="sobel"]').click();
  await page.locator('button[data-filter="invert"]').click();
  await page.locator('.filter-step-toggle').first().click();

  await expect(page.locator('#btn-download')).toBeEnabled();
  await expect(await download_filename(page)).toBe(
    'imgproc-sobel-40-off-invert.png',
  );

  await page.locator('.filter-step-toggle').last().click();
  await expect(page.locator('#btn-download')).toBeEnabled();
  await expect
    .poll(() =>
      page.locator('#canvas').evaluate((canvas) => canvas.toDataURL()),
    )
    .toBe(original);
  await expect(await download_filename(page)).toBe(
    'imgproc-sobel-40-off-invert-off.png',
  );
});

test('traite une image à la taille maximale sous une rafale de requêtes', async ({
  page,
}) => {
  test.setTimeout(60_000);
  await page.goto('/');

  const pngBytes = await page.evaluate(async () => {
    const image = document.createElement('canvas');
    image.width = 2048;
    image.height = 2048;

    const context = image.getContext('2d');
    if (!context) {
      throw new Error('Impossible de créer le contexte canvas du test.');
    }

    const pixels = context.createImageData(image.width, image.height);
    for (let y = 0; y < image.height; y += 1) {
      for (let x = 0; x < image.width; x += 1) {
        const offset = (y * image.width + x) * 4;
        pixels.data[offset] = (x * 7 + y * 3) % 256;
        pixels.data[offset + 1] = (x * 5 + y * 11) % 256;
        pixels.data[offset + 2] = (x * 13 + y * 17) % 256;
        pixels.data[offset + 3] = 255;
      }
    }
    context.putImageData(pixels, 0, 0);

    const blob = await new Promise((resolve) =>
      image.toBlob(resolve, 'image/png'),
    );
    if (!blob) {
      throw new Error('Impossible de créer le PNG du test.');
    }

    return Array.from(new Uint8Array(await blob.arrayBuffer()));
  });

  await page.locator('#file-input').setInputFiles({
    name: 'stress-2048.png',
    mimeType: 'image/png',
    buffer: Buffer.from(pngBytes),
  });

  await expect(page.locator('#canvas')).toHaveJSProperty('width', 2048);
  await expect(page.locator('#canvas')).toHaveJSProperty('height', 2048);

  const result = await page.evaluate(async () => {
    const { compute_in_worker } = await import('/js/worker-client.js');
    const width = 2048;
    const height = 2048;
    const data = new Uint8Array(width * height * 4);
    for (let y = 0; y < height; y += 1) {
      for (let x = 0; x < width; x += 1) {
        const offset = (y * width + x) * 4;
        data[offset] = (x * 7 + y * 3) % 256;
        data[offset + 1] = (x * 5 + y * 11) % 256;
        data[offset + 2] = (x * 13 + y * 17) % 256;
        data[offset + 3] = 255;
      }
    }

    const chains = [
      [{ filter: 'invert', param: 0 }],
      [{ filter: 'gray', param: 0 }],
      [{ filter: 'sobel', param: 40 }],
      [{ filter: 'pixelate', param: 16 }],
      [{ filter: 'blur', param: 20 }],
      [
        { filter: 'pixelate', param: 8 },
        { filter: 'sobel', param: 40 },
        { filter: 'invert', param: 0 },
      ],
    ];

    const responses = await Promise.all(
      chains.map((filters, index) => {
        const input = new Uint8Array(data);
        return compute_in_worker(filters, input, width, height).then((msg) => ({
          index,
          size: msg.data.byteLength,
        }));
      }),
    );

    return responses;
  });

  expect(result).toHaveLength(6);
  expect(result.every(({ size }) => size === 2048 * 2048 * 4)).toBe(true);
});
