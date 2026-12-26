#!/usr/bin/env node
/*
 * Copyright (c) 2026 Fordima Inc. All rights reserved.
 * Licensed under the Fordima Public License (FPL) v1.0.
 * See the LICENSE file in the project root for full license information.
 */

/**
 * Generates the parity fixtures of FvalNum.
 *
 * Every expected result is produced by the reference
 * implementation, ValiNum 2.3.0 (TypeScript), so that the
 * Rust engine of FvalNum 3.0.0 and every SDK can prove they
 * behave exactly like it.
 *
 * Usage:
 *   node tools/fixtures/generate.mjs [--from <dir>]
 *
 * <dir> is ValiNum 2.3.0 compiled to ES modules (the src/
 * tree of the v2.3.0 tag run through tsc). Without --from,
 * the script builds it itself from the v2.3.0 git tag
 * (needs git, and npx to fetch TypeScript).
 *
 * Writes:
 *   fixtures/parity.json      every case (used by the core)
 *   fixtures/parity-sdk.json  a smaller set for the SDKs
 */

import { execFileSync, execSync } from "node:child_process";
import { mkdtempSync, writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..", "..");

function buildReference() {
  const dir = mkdtempSync(join(tmpdir(), "valinum-2.3.0-"));
  const git = (args) => execFileSync("git", args, { cwd: root, maxBuffer: 1 << 26 });
  const files = git(["ls-tree", "-r", "--name-only", "v2.3.0", "src"])
    .toString()
    .split("\n")
    .filter((f) => f.endsWith(".ts"));
  for (const file of files) {
    mkdirSync(dirname(join(dir, file)), { recursive: true });
    writeFileSync(join(dir, file), git(["show", `v2.3.0:${file}`]));
  }
  execSync(
    [
      "npx -y -p typescript@5.9 tsc",
      "--target ES2020 --module ESNext --moduleResolution bundler --strict --skipLibCheck",
      `--rootDir "${join(dir, "src")}" --outDir "${join(dir, "js")}"`,
      ...files.map((f) => `"${join(dir, f)}"`),
    ].join(" "),
    { stdio: "inherit", shell: true }
  );
  writeFileSync(join(dir, "js", "package.json"), '{"type":"module"}');
  return join(dir, "js");
}

const fromIndex = process.argv.indexOf("--from");
const refDir = fromIndex > 0 ? resolve(process.argv[fromIndex + 1]) : buildReference();
const ref = (p) => import(pathToFileURL(join(refDir, p)).href);

const lib = await ref("index.js");
const { COUNTRIES } = await ref("countries/index.js");

/* Country code → dedicated validator of ValiNum 2.3.0. */
const VALIDATORS = {
  CD: lib.validateDRC, CG: lib.validateCongoBrazzaville, CM: lib.validateCameroon,
  CI: lib.validateIvoryCoast, SN: lib.validateSenegal, AO: lib.validateAngola,
  GA: lib.validateGabon, CF: lib.validateCentralAfricanRepublic,
  GQ: lib.validateEquatorialGuinea, NG: lib.validateNigeria, BJ: lib.validateBenin,
  TG: lib.validateTogo, GH: lib.validateGhana, ZM: lib.validateZambia,
  BF: lib.validateBurkinaFaso, BW: lib.validateBotswana, ZW: lib.validateZimbabwe,
  MZ: lib.validateMozambique, SS: lib.validateSouthSudan, KE: lib.validateKenya,
  UG: lib.validateUganda, RW: lib.validateRwanda, BI: lib.validateBurundi,
  TZ: lib.validateTanzania, MW: lib.validateMalawi, NA: lib.validateNamibia,
};

const CODES = Object.keys(COUNTRIES);

/* Deterministic PRNG (mulberry32), so the file is stable. */
let seed = 0x46564e33; // "FVN3"
function rand() {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const pick = (list) => list[Math.floor(rand() * list.length)];
const digits = (n) => Array.from({ length: n }, () => Math.floor(rand() * 10)).join("");

/* ---------------------------------------------------------------- */

const cases = [];
const seen = new Set();

function run(fn) {
  try {
    return { expected: fn() };
  } catch (error) {
    return {
      expectedFault: {
        kind: error instanceof RangeError ? "UNSUPPORTED_COUNTRY" : "INVALID_INPUT",
        message: error.message,
      },
    };
  }
}

function normalizeResult(result) {
  // lineType is always present in the 3.0.0 contract.
  return { ...result, lineType: result.lineType ?? null };
}

function add(input, options, country, tags) {
  const key = JSON.stringify([input, options ?? null, country ?? null]);
  if (seen.has(key)) return;
  seen.add(key);

  const outcome = run(() =>
    country
      ? VALIDATORS[country](input, options ?? {})
      : lib.validate(input, options ?? {})
  );
  if (outcome.expected) outcome.expected = normalizeResult(outcome.expected);

  const entry = { input };
  if (options && Object.keys(options).length) entry.options = options;
  if (country) entry.validateCountry = country;
  Object.assign(entry, outcome);
  entry.tags = tags;
  cases.push(entry);
}

/* A national number matching a range (and its pattern, if any). */
function numberFor(definition, range) {
  const len = definition.nationalLength;
  for (let i = 0; i < 5000; i++) {
    const n = (range.prefix + digits(len)).slice(0, len);
    if (!range.pattern || range.pattern.test(n)) return n;
  }
  return null;
}

function separated(text) {
  const seps = [" ", "-", ".", "  ", " - "];
  let out = "";
  for (let i = 0; i < text.length; i++) {
    out += text[i];
    if (i > 0 && i < text.length - 1 && rand() < 0.3) out += pick(seps);
  }
  return out;
}

/* 1. Every range of every country, in every writing. */
for (const code of CODES) {
  const d = COUNTRIES[code];
  const cc = d.info.dialCode;
  const trunk = d.trunkPrefix ?? "";

  d.ranges.forEach((range, index) => {
    const n = numberFor(d, range);
    if (!n) throw new Error(`No number for ${code} ${range.prefix}`);
    const tags = ["range", code];
    const sdk = index < 3;
    const t = sdk ? [...tags, "sdk"] : tags;

    add(trunk + n, undefined, undefined, t);
    add(`+${cc}${n}`, undefined, undefined, t);
    add(`00${cc}${n}`, undefined, undefined, tags);
    add(`${cc}${n}`, undefined, undefined, tags);
    add(`+${cc} ${separated(n)}`, undefined, undefined, tags);
    add(` (${trunk}${n.slice(0, 2)}) ${n.slice(2, 5)}-${n.slice(5)} `, undefined, undefined, tags);
    if (trunk) {
      add(n, undefined, undefined, tags);
      add(`+${cc}${trunk}${n}`, undefined, undefined, t);
    }
    add(trunk + n, { country: code }, undefined, t);
    add(trunk + n, undefined, code, t);
    add(`+${cc}${n}`, { strict: true }, undefined, t);
    add(trunk + n, { strict: true }, undefined, t);
    add(`00${cc}${n}`, { accept00Prefix: false }, undefined, t);
    add(trunk + n, { defaultCountry: code }, undefined, tags);

    if (range.pattern) {
      // A number with the right prefix that the pattern refuses.
      for (let i = 0; i < 200; i++) {
        const bad = (range.prefix + digits(d.nationalLength)).slice(0, d.nationalLength);
        if (!range.pattern.test(bad)) {
          add(bad, { country: code }, undefined, [...t, "pattern"]);
          add(`+${cc}${bad}`, undefined, undefined, [...t, "pattern"]);
          break;
        }
      }
    }
  });

  /* Lengths and unknown prefixes. */
  const sample = numberFor(d, d.ranges[0]);
  const t = ["length", code, "sdk"];
  add(trunk + sample.slice(0, -1), { country: code }, undefined, t);
  add(trunk + sample + "1", { country: code }, undefined, t);
  add(`+${cc}${sample.slice(0, -1)}`, undefined, undefined, t);
  add(`+${cc}${sample}12`, undefined, undefined, t);
  add(`+${cc}`, undefined, undefined, t);
  for (let i = 0; i < 6; i++) {
    add(`+${cc}${digits(d.nationalLength)}`, undefined, undefined, ["prefix", code]);
    add(digits(d.nationalLength), { country: code }, undefined, ["prefix", code]);
  }
}

/* 2. Hand-written cases from the ValiNum documentation and tests. */
const handWritten = [
  ["", undefined], ["   ", undefined], ["+", undefined], ["00", undefined],
  ["+243 82 470 8027", undefined], ["0824708027", undefined], ["082-470-8027", undefined],
  ["(082) 470.80.27", undefined], ["00243824708027", undefined], ["243824708027", undefined],
  ["+2430824708027", undefined], ["+243824708027", { strict: true }],
  ["0824708027", { strict: true }], ["243824708027", { strict: true }],
  ["00243824708027", { accept00Prefix: false }], ["+33612345678", undefined],
  ["+1 202 555 0100", undefined], ["+44", undefined], ["0824708O27", undefined],
  ["082470802a", undefined], ["+243abc", undefined], ["abc", undefined],
  ["+243 82 470 8027 ext 1", undefined], ["082470802", undefined], ["08247080271", undefined],
  ["0874708027", undefined], ["70123456", undefined], ["0712 345 678", undefined],
  ["771234567", undefined], ["677123456", undefined], ["237677123456", undefined],
  ["0712345678", undefined], ["0612345678", undefined], ["0241234567", undefined],
  ["\t+243824708027\n", undefined], ["\u00a0+243\u00a0824708027\u3000", undefined],
  ["\ufeff0824708027", undefined], ["\u0085+243824708027", undefined],
  ["+243\u2009824708027", undefined], ["+243_824708027", undefined],
  ["+243/824708027", undefined], ["++243824708027", undefined], ["0+243824708027", undefined],
  ["٠٨٢٤٧٠٨٠٢٧", undefined], ["０８２４７０８０２７", undefined], ["+243 824 708 027 ", undefined],
  ["0824708027", { country: "cd" }], ["0824708027", { country: "XX" }],
  ["0824708027", { defaultCountry: "XX" }], ["0824708027", { defaultCountry: "" }],
  ["0824708027", { country: "" }], ["0824708027", { countries: [] }],
  ["0824708027", { countries: ["XX"] }], ["771234567", { countries: ["SN"] }],
  ["771234567", { countries: ["sn", "CM"] }], ["771234567", { countries: ["SN", "SN"] }],
  ["0712345678", { countries: ["KE", "KE"] }], ["771234567", { defaultCountry: "SN" }],
  ["771234567", { defaultCountry: "SN", countries: ["CM"] }],
  ["+221771234567", { countries: ["CM"] }], ["+221771234567", { country: "CM" }],
  ["0824708027", { defaultCountry: "ß" }], ["0712345678", { defaultCountry: "ke" }],
];
for (const [input, options] of handWritten) add(input, options, undefined, ["hand", "sdk"]);
for (const code of CODES) {
  add("", undefined, code, ["hand", "sdk"]);
  add("+33612345678", undefined, code, ["hand", "sdk"]);
}

/* 3. Fuzz: random inputs, random options. */
const prefixes = ["", "", "0", "00", "+", "+2", "+24", "+0", "000"];
const optionSets = [
  undefined, undefined, undefined, { strict: true }, { accept00Prefix: false },
  { defaultCountry: "SN" }, { defaultCountry: "KE" }, { countries: ["CM", "CI", "TZ"] },
  { countries: ["NG", "GH"], defaultCountry: "GH" }, { strict: true, accept00Prefix: false },
];
for (let i = 0; i < 4000; i++) {
  const code = pick(CODES);
  const d = COUNTRIES[code];
  const style = rand();
  let input;
  if (style < 0.35) {
    input = pick(["", "0", "+", "00", ""]) + d.info.dialCode + digits(d.nationalLength + Math.floor(rand() * 3) - 1);
  } else if (style < 0.7) {
    input = (d.trunkPrefix && rand() < 0.6 ? d.trunkPrefix : "") + digits(d.nationalLength + Math.floor(rand() * 3) - 1);
  } else {
    input = pick(prefixes) + digits(4 + Math.floor(rand() * 12));
  }
  if (rand() < 0.25) input = separated(input);
  if (rand() < 0.03) input = input.slice(0, 3) + pick(["x", "é", "#", "\u00a0", "/"]) + input.slice(3);
  const forceCountry = rand() < 0.1;
  add(
    input,
    forceCountry ? { country: code } : pick(optionSets),
    rand() < 0.05 ? code : undefined,
    i < 300 ? ["fuzz", "sdk"] : ["fuzz"]
  );
}

/* ---------------------------------------------------------------- */

function write(file, list) {
  const body = list.map((c) => "  " + JSON.stringify(c)).join(",\n");
  writeFileSync(file, `[\n${body}\n]\n`);
}

mkdirSync(join(root, "fixtures"), { recursive: true });
write(join(root, "fixtures", "parity.json"), cases);
const strip = ({ tags, ...rest }) => rest;
write(join(root, "fixtures", "parity-sdk.json"), cases.filter((c) => c.tags.includes("sdk")).map(strip));

console.log(`parity.json: ${cases.length} cases, parity-sdk.json: ${cases.filter((c) => c.tags.includes("sdk")).length} cases`);
