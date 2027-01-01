'use strict';
// node --test tests/
const test = require('node:test');
const assert = require('node:assert');
const Calc = require('../calc.js');
const cases = require('./golden/calc.json');

for (const c of cases) {
  test(c.name, () => assert.deepStrictEqual(JSON.parse(JSON.stringify(Calc.compute(c.entries, c.cfg, c.upTo))), c.rows));
}
