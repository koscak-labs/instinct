// Python-compatible helpers for the bench scripts that were ported from Python.
// Node 22, standard library only. They exist so the ports print the same bytes the Python scripts printed.

// Characters str.split() / str.strip() treat as whitespace.
const WS = '\\t\\n\\v\\f\\r \\x1c-\\x1f\\x85\\xa0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000';
export const words = (s) => s.split(new RegExp(`[${WS}]+`)).filter(Boolean);
export const strip = (s) => s.replace(new RegExp(`^[${WS}]+|[${WS}]+$`, 'g'), '');
// str.splitlines(): line boundaries are dropped; a final empty piece is omitted.
export const splitlines = (s) => {
  const parts = s.split(new RegExp('\\r\\n|[\\n\\r\\v\\f\\x1c\\x1d\\x1e\\x85\\u2028\\u2029]'));
  if (parts.length && parts[parts.length - 1] === '') parts.pop();
  return parts;
};

// A JSON number that was written as a float in the source (1.0, 2e3) must stay a float when printed.
export class PyFloat {
  constructor(value) { this.value = value; }
}

// JSON.parse that keeps floats as PyFloat and integers beyond 2^53 as BigInt, like Python's json.loads.
export function parse(text) {
  return JSON.parse(text, (key, value, context) => {
    if (typeof value !== 'number' || !context || typeof context.source !== 'string') return value;
    if (/[.eE]/.test(context.source)) return new PyFloat(value);
    return Number.isSafeInteger(value) ? value : BigInt(context.source);
  });
}

// repr(float) as Python prints it.
export function floatRepr(x) {
  if (Number.isNaN(x)) return 'NaN';
  if (!Number.isFinite(x)) return x > 0 ? 'Infinity' : '-Infinity';
  if (x === 0) return Object.is(x, -0) ? '-0.0' : '0.0';
  const [mantissa, exp] = Math.abs(x).toExponential().split('e');
  const digits = mantissa.replace('.', '');
  const decpt = Number(exp) + 1;
  const sign = x < 0 ? '-' : '';
  if (decpt > -4 && decpt <= 16) {
    if (decpt <= 0) return sign + '0.' + '0'.repeat(-decpt) + digits;
    if (decpt >= digits.length) return sign + digits + '0'.repeat(decpt - digits.length) + '.0';
    return sign + digits.slice(0, decpt) + '.' + digits.slice(decpt);
  }
  const e = decpt - 1;
  const body = digits.length > 1 ? digits[0] + '.' + digits.slice(1) : digits;
  return sign + body + 'e' + (e < 0 ? '-' : '+') + String(Math.abs(e)).padStart(2, '0');
}

const SHORT = { '"': '\\"', '\\': '\\\\', '\n': '\\n', '\r': '\\r', '\t': '\\t', '\b': '\\b', '\f': '\\f' };
function quote(s, ensureAscii) {
  const re = ensureAscii ? /[^\x20-\x7e]|["\\]/g : /[\x00-\x1f"\\]/g;
  return '"' + s.replace(re, (c) => SHORT[c] ?? '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0')) + '"';
}

// json.dumps(value, indent=..., ensure_ascii=..., separators=...) with Python's formatting.
export function dumps(value, { indent = null, ensureAscii = true, separators = null } = {}) {
  const [item, key] = separators ?? (indent === null ? [', ', ': '] : [',', ': ']);
  const walk = (v, depth) => {
    if (v === null) return 'null';
    if (v === true) return 'true';
    if (v === false) return 'false';
    if (typeof v === 'string') return quote(v, ensureAscii);
    if (typeof v === 'bigint') return v.toString();
    if (v instanceof PyFloat) return floatRepr(v.value);
    if (typeof v === 'number') return Number.isInteger(v) ? String(v) : floatRepr(v);
    const pad = (n) => '\n' + ' '.repeat(indent * n);
    if (Array.isArray(v)) {
      if (!v.length) return '[]';
      const inner = v.map((x) => walk(x, depth + 1));
      return indent === null ? '[' + inner.join(item) + ']' : '[' + pad(depth + 1) + inner.join(item + pad(depth + 1)) + pad(depth) + ']';
    }
    const entries = Object.entries(v);
    if (!entries.length) return '{}';
    const inner = entries.map(([k, x]) => quote(k, ensureAscii) + key + walk(x, depth + 1));
    return indent === null ? '{' + inner.join(item) + '}' : '{' + pad(depth + 1) + inner.join(item + pad(depth + 1)) + pad(depth) + '}';
  };
  return walk(value, 0);
}

// Python's random.Random for the methods the benches use: seed(int), getrandbits(k <= 32), shuffle.
export class PyRandom {
  constructor(seed) {
    this.mt = new Uint32Array(624);
    this.index = 624;
    let n = BigInt(seed);
    if (n < 0n) n = -n;
    const key = [];
    do { key.push(Number(n & 0xffffffffn)); n >>= 32n; } while (n > 0n);
    this.initByArray(key);
  }
  initGenrand(s) {
    const mt = this.mt;
    mt[0] = s >>> 0;
    for (let i = 1; i < 624; i++) {
      const prev = mt[i - 1] ^ (mt[i - 1] >>> 30);
      mt[i] = (Math.imul(1812433253, prev) + i) >>> 0;
    }
    this.index = 624;
  }
  initByArray(key) {
    this.initGenrand(19650218);
    const mt = this.mt;
    let i = 1, j = 0;
    for (let k = Math.max(624, key.length); k; k--) {
      const prev = mt[i - 1] ^ (mt[i - 1] >>> 30);
      mt[i] = ((mt[i] ^ Math.imul(prev, 1664525)) + key[j] + j) >>> 0;
      i++; j++;
      if (i >= 624) { mt[0] = mt[623]; i = 1; }
      if (j >= key.length) j = 0;
    }
    for (let k = 623; k; k--) {
      const prev = mt[i - 1] ^ (mt[i - 1] >>> 30);
      mt[i] = ((mt[i] ^ Math.imul(prev, 1566083941)) - i) >>> 0;
      i++;
      if (i >= 624) { mt[0] = mt[623]; i = 1; }
    }
    mt[0] = 0x80000000;
    this.index = 624;
  }
  uint32() {
    const mt = this.mt;
    if (this.index >= 624) {
      for (let k = 0; k < 624; k++) {
        const y = (mt[k] & 0x80000000) | (mt[(k + 1) % 624] & 0x7fffffff);
        mt[k] = mt[(k + 397) % 624] ^ (y >>> 1) ^ (y & 1 ? 0x9908b0df : 0);
      }
      this.index = 0;
    }
    let y = mt[this.index++];
    y ^= y >>> 11;
    y ^= (y << 7) & 0x9d2c5680;
    y ^= (y << 15) & 0xefc60000;
    y ^= y >>> 18;
    return y >>> 0;
  }
  getrandbits(k) {
    if (k < 1 || k > 32) throw new RangeError('getrandbits supports 1..32 bits');
    return this.uint32() >>> (32 - k);
  }
  randbelow(n) {
    const k = 32 - Math.clz32(n);
    let r = this.getrandbits(k);
    while (r >= n) r = this.getrandbits(k);
    return r;
  }
  shuffle(list) {
    for (let i = list.length - 1; i > 0; i--) {
      const j = this.randbelow(i + 1);
      [list[i], list[j]] = [list[j], list[i]];
    }
  }
}
