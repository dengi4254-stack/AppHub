#!/usr/bin/env node
// Обёртка над svelte-check.
//
// svelte-check 4.8 работает с TypeScript 7 (tsgo) через
// @sveltejs/ts-content-mapper — это экспериментальный режим. На Windows
// процесс content mapper иногда падает при старте (TS18069 / TS18070), и вся
// проверка завершается ошибкой инфраструктуры, хотя код валиден. Повторяем
// запуск только при этой инфраструктурной ошибке; любые настоящие ошибки
// типов/диагностики Svelte возвращаются как есть с первого раза.

import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import path from 'node:path';

const require = createRequire(import.meta.url);
const pkgDir = path.dirname(require.resolve('svelte-check/package.json'));
const binPath = path.join(pkgDir, 'bin', 'svelte-check');
const args = [binPath, '--tsconfig', './tsconfig.json'];

const MAX_ATTEMPTS = 4;
const MAPPER_FAILURE = /TS18069|TS18070/;

for (let attempt = 1; attempt <= MAX_ATTEMPTS; attempt += 1) {
  const result = spawnSync(process.execPath, args, {
    encoding: 'utf8',
    env: { ...process.env, FORCE_COLOR: '0' },
  });
  const output = `${result.stdout ?? ''}${result.stderr ?? ''}`;
  process.stdout.write(output);

  if (result.status === 0) {
    if (attempt > 1) {
      console.log(`svelte-check: content mapper не запустился с попытки ${attempt - 1}, проверка пройдена с попытки ${attempt}.`);
    }
    process.exit(0);
  }

  if (MAPPER_FAILURE.test(output) && attempt < MAX_ATTEMPTS) {
    console.error(`svelte-check: сбой процесса content mapper (попытка ${attempt} из ${MAX_ATTEMPTS}), повторяем…`);
    continue;
  }

  process.exit(result.status ?? 1);
}
