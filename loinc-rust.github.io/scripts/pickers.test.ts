// Browser checks for spec/locales-for-global-sharing-with-svelte.
import assert from 'node:assert/strict';
import test from 'node:test';
import { chromium } from 'playwright-core';
import { preview } from 'vite';
import { LOCALES, LOCALE_LABELS, LOCALE_TAGS, localeDir, localePath } from '../src/lib/locales.ts';

test('translated pages and header menus fit narrow screens in both reading directions', async (t) => {
	const server = await preview({
		configFile: false,
		build: { outDir: 'build' },
		preview: { host: '127.0.0.1', port: 0 }
	});
	t.after(() => server.close());
	const browser = await chromium.launch(
		process.env.CHROME_BIN ? { executablePath: process.env.CHROME_BIN } : { channel: 'chrome' }
	);
	t.after(() => browser.close());
	const page = await browser.newPage({
		baseURL: server.resolvedUrls!.local[0],
		viewport: { width: 320, height: 568 }
	});
	const errors: string[] = [];
	page.setDefaultTimeout(15000);
	page.on('pageerror', (error) => errors.push(error.message));

	// Measure the prerendered menus at each size without persisting preferences.
	for (const locale of LOCALES) {
		await page.goto(localePath(locale));
		assert.equal(await page.locator('html').getAttribute('lang'), LOCALE_TAGS[locale]);
		assert.equal(await page.locator('html').getAttribute('dir'), localeDir(locale));
		const problems = await page.evaluate(() => {
			const root = document.documentElement;
			const menus = document.querySelectorAll<HTMLElement>('.header-utilities [class$="-picker-list"]');
			const problems: string[] = [];
			if (menus.length !== 4) problems.push('missing header menu');
			for (const size of ['small', 'medium', 'large', 'x-large']) {
				root.dataset.textSize = size;
				if (root.scrollWidth > root.clientWidth) problems.push(size + ' page overflow');
				for (const menu of menus) {
					menu.hidden = false;
					const { left, right } = menu.getBoundingClientRect();
					if (!menu.clientWidth || left < 0 || right > root.clientWidth || menu.scrollWidth > menu.clientWidth) {
						problems.push(size + ' ' + menu.className);
					}
					menu.hidden = true;
				}
			}
			delete root.dataset.textSize;
			return problems;
		});
		assert.deepEqual(problems, [], locale);
	}

	// Exercise real clicks and Escape after hydration, including a locale change.
	// On macOS Chrome can offer the OS share sheet. Exercise the site's
	// share menu consistently, without opening any system UI.
	await page.addInitScript(() => Object.defineProperty(navigator, 'share', { value: undefined }));
	await page.goto('/en-us/', { waitUntil: 'networkidle' });
	await page.locator('.text-size-picker-button').click();
	await page.locator('.text-size-picker-option').last().click();
	await page.locator('html[data-text-size="x-large"]').waitFor();
	for (const locale of ['en-us', 'ar-eg', 'fr-fr', 'zh-tw'] as const) {
		if (locale !== 'en-us') {
			await page.locator('.locale-picker-button').click();
			await page.getByRole('option', { name: LOCALE_LABELS[locale], exact: true }).click();
			await page.waitForURL('**' + localePath(locale));
			await page.locator(`html[lang="${LOCALE_TAGS[locale]}"][dir="${localeDir(locale)}"]`).waitFor();
		}
		for (const name of ['locale', 'theme', 'text-size', 'share']) {
			const button = page.locator('.' + name + '-picker-button');
			const menu = page.locator('.' + name + '-picker-list');
			const main = page.locator('main');
			const before = await main.boundingBox();
			await button.click();
			await menu.waitFor();
			const box = await menu.boundingBox();
			assert.ok(box && box.x >= 0 && box.x + box.width <= 320, locale + ' ' + name);
			assert.ok(box.y >= 0 && box.y + box.height <= 568, locale + ' ' + name + ' outside viewport');
			if (name === 'locale') {
				const option = await menu.locator('[aria-selected="true"]').boundingBox();
				// Allow rounding to a whole pixel when scrolling the list.
				assert.ok(option && option.y >= box.y - 1 &&
					option.y + option.height <= box.y + box.height + 1, locale + ' selection clipped');
			}
			assert.deepEqual(await main.boundingBox(), before, locale + ' ' + name + ' moved the page');
			await page.keyboard.press('Escape');
			await menu.waitFor({ state: 'hidden' });
		}
	}
	assert.deepEqual(errors, []);
});
