'use strict';
// Records what calc.js returns today. Run ONCE against the original engine:
//   node tests/golden/generate.js
// Do not re-run it to make a failing test pass: the saved file is the reference.
const fs = require('fs');
const path = require('path');
const Calc = require('../../calc.js');

const e = (date, type, value) => ({ date, type, value });
const cfg = (start, share, startDate = '2026-01-01') => ({ start, startDate, share });
const cases = [];
const add = (name, config, upTo, entries) => cases.push({ name, cfg: config, upTo, entries });

add('no entries', cfg(1000, 70), '2026-01-05', []);
add('zero start, no entries', cfg(0, 70), '2026-01-03', []);
add('share missing falls back to 70', { start: 1000, startDate: '2026-01-01' }, '2026-01-03', [e('2026-01-02', 'income', 100)]);
for (const t of Calc.TYPES) add('single ' + t, cfg(1000, 70), '2026-01-03', [e('2026-01-02', t, 150)]);
add('all types same day', cfg(1000, 70), '2026-01-02', Calc.TYPES.map((t, i) => e('2026-01-01', t, 50 * (i + 1))));
add('several entries of one type are summed', cfg(1000, 70), '2026-01-02', [e('2026-01-01', 'expenses', 20), e('2026-01-01', 'expenses', 35.5), e('2026-01-01', 'expenses', 12.25)]);
add('outcome bigger than free pool eats backup', cfg(1000, 70), '2026-01-04', [e('2026-01-02', 'outcome', 800), e('2026-01-03', 'income', 200)]);
add('danger, then stays in danger', cfg(100, 70), '2026-01-05', [e('2026-01-02', 'expenses', 150), e('2026-01-04', 'expenses', 30)]);
add('danger, then recovery', cfg(100, 70), '2026-01-06', [e('2026-01-02', 'expenses', 150), e('2026-01-03', 'income', 500), e('2026-01-05', 'outcome', 40)]);
add('danger, recovery with outcome same day', cfg(100, 70), '2026-01-04', [e('2026-01-02', 'outcome', 180), e('2026-01-03', 'income', 400), e('2026-01-03', 'outcome', 60)]);
add('balance exactly zero', cfg(100, 70), '2026-01-04', [e('2026-01-02', 'expenses', 100), e('2026-01-03', 'income', 10)]);
add('centimes 0.1 + 0.2', cfg(0, 70), '2026-01-04', [e('2026-01-01', 'income', 0.1), e('2026-01-02', 'income', 0.2), e('2026-01-03', 'expenses', 0.3)]);
add('rounding edges at .25 and .75', cfg(0, 50), '2026-01-04', [e('2026-01-01', 'income', 0.5), e('2026-01-02', 'income', 1), e('2026-01-03', 'income', 0.01)]);
add('share 0', cfg(1000, 0), '2026-01-04', [e('2026-01-02', 'income', 100), e('2026-01-03', 'outcome', 50)]);
add('share 100', cfg(1000, 100), '2026-01-04', [e('2026-01-02', 'income', 100), e('2026-01-03', 'expenses', 50)]);
add('entries outside the range are ignored', cfg(1000, 70, '2026-01-10'), '2026-01-12', [e('2026-01-05', 'expenses', 500), e('2026-01-11', 'expenses', 5), e('2026-01-20', 'income', 900)]);
add('leap day and month ends', cfg(500, 70, '2028-02-27'), '2028-03-02', [e('2028-02-29', 'expenses', 29.99), e('2028-03-01', 'income', 100)]);
add('year change', cfg(500, 70, '2026-12-30'), '2027-01-02', [e('2026-12-31', 'outcome', 45), e('2027-01-01', 'income', 3000)]);

// Seeded random months, so the file is the same on every machine.
function rng(seed) {
  return () => {
    seed = (seed + 0x6D2B79F5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const shares = [70, 70, 70, 50, 65, 85];
for (let k = 1; k <= 24; k++) {
  const r = rng(k);
  const centimes = k % 2 === 0;
  const amount = (max) => (centimes ? Math.max(1, Math.round(r() * max * 100)) / 100 : Math.max(1, Math.round(r() * max)));
  const first = Calc.dayNum('2026-01-01');
  const entries = [];
  for (let d = 0; d < 60; d++) {
    const date = Calc.dayStr(first + d);
    if (d % 30 === 0) entries.push(e(date, 'income', amount(3000)));
    for (let n = Math.floor(r() * 4); n > 0; n--) {
      const x = r();
      entries.push(e(date, x < 0.6 ? 'expenses' : x < 0.85 ? 'outcome' : x < 0.93 ? 'credit' : 'debit', amount(90)));
    }
  }
  add('random ' + (centimes ? 'centimes' : 'whole') + ' #' + k, cfg(amount(1500), shares[k % shares.length]), '2026-03-01', entries);
}

const list = cases.map((c) => ({ ...c, rows: Calc.compute(c.entries, c.cfg, c.upTo) }));
const lines = list.map((c) => JSON.stringify(c)).join(',\n');
fs.writeFileSync(path.join(__dirname, 'calc.json'), '[\n' + lines + '\n]\n');
console.log(list.length + ' cases, ' + list.reduce((a, c) => a + c.rows.length, 0) + ' days');
