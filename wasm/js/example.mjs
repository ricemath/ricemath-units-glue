import { readFileSync } from 'node:fs';
import { load, UnitsGlueError } from './units-glue.js';

const m = await load(readFileSync(process.argv[2]));
const foot = m.f64.findUnit('ft');
console.log('foot factor:', foot.value);
console.log('force base:', m.f64.formatBase(m.f64.parseUnit('kg*m/s^2').exponents, 64));
console.log('square foot factor:', m.f64.factorValue(m.f64.power(foot, 2)));
console.log('3 ft in m:', m.f64.convert(3, foot, m.f64.findUnit('m')));
console.log('32 degF in degC (f32):', m.f32.convertText(32, 'degF', 'degC'));
try {
  m.f64.root(foot, 0);
} catch (error) {
  if (!(error instanceof UnitsGlueError)) throw error;
  console.log(`root error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
