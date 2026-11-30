#!/usr/bin/env node

import { existsSync } from 'node:fs';
import { copyFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const scriptDir = path.dirname(fileURLToPath(import.meta.url));
const familyRoot = path.resolve(scriptDir, '..');
const repositoryRoot = path.resolve(familyRoot, '../..');
const generatorPath = path.resolve(repositoryRoot, '../sdkwork-sdk-generator/bin/sdkgen.js');
const authorityPath = path.join(repositoryRoot, 'apis/app-api/settings/sdkwork-settings-app-api.openapi.json');
const inputPath = path.join(familyRoot, 'openapi/sdkwork-settings-app-api.sdkgen.json');
const outputPath = path.join(familyRoot, 'sdkwork-settings-app-sdk-typescript/generated/server-openapi');

if (!existsSync(generatorPath)) {
  throw new Error(`Canonical SDK generator is missing: ${generatorPath}`);
}
if (!existsSync(authorityPath)) {
  throw new Error(`Settings app API authority is missing: ${authorityPath}`);
}

copyFileSync(authorityPath, inputPath);
const dryRun = process.argv.includes('--dry-run');
const args = [
  generatorPath,
  'generate',
  '-i', inputPath,
  '-o', outputPath,
  '-n', 'sdkwork-settings-app-sdk',
  '-t', 'app',
  '-l', 'typescript',
  '--base-url', 'http://localhost:8080',
  '--api-prefix', '/app/v3/api',
  '--package-name', '@sdkwork/settings-app-sdk',
  '--standard-profile', 'sdkwork-v3',
  '--sdk-root', familyRoot,
  '--sdk-name', 'sdkwork-settings-app-sdk',
  '--fixed-sdk-version', '0.1.0',
  '--no-sync-published-version',
];

if (dryRun) {
  args.push('--dry-run', '--json');
}

const result = spawnSync(process.execPath, args, { stdio: 'inherit' });
process.exit(result.status ?? 1);
