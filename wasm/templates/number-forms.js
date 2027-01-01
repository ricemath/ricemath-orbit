/** Generated inventory: member, core name, input specification, result shape, forms, exact formula. */
export const inventory = /* INVENTORY */;

/** Reduce an internal exact result; inputs are checked separately. */
function reduce(/** @type {bigint} */ num, /** @type {bigint} */ den) {
  if (den === 0n) throw new RangeError("zero denominator");
  if (den < 0n) { num = -num; den = -den; }
  let a = num < 0n ? -num : num, b = den;
  while (b) { const r = a % b; a = b; b = r; }
  return Object.freeze({ num: num / a, den: den / a });
}

/** Validate signed 64-bit parts before reduction. */
function ratio(/** @type {unknown} */ value) {
  const r = typeof value === "bigint" ? { num: value, den: 1n } :
    /** @type {import('./number-forms.js').Ratio} */ (value);
  if (!r || typeof r.num !== "bigint" || typeof r.den !== "bigint") {
    throw new TypeError("expected bigint or { num, den } with bigint parts");
  }
  for (const part of [r.num, r.den]) {
    if (part < -(1n << 63n) || part >= (1n << 63n)) throw new RangeError("outside signed 64-bit range");
  }
  return reduce(r.num, r.den);
}

/** Rounded forms reject integral values that would lose integer bits. */
function rounded(/** @type {unknown} */ value) {
  const r = ratio(value), n = Number(r.num);
  if (r.den === 1n && BigInt(n) !== r.num) throw new RangeError("integer is not exactly representable as a number");
  return n / Number(r.den);
}

/** Map a declared input shape, preserving exact count and direction selectors. */
function mapInput(/** @type {unknown} */ value, /** @type {string} */ shape,
  /** @type {(x: unknown) => unknown} */ real, /** @type {Record<string, string>} */ shapes) {
  if (!shape) return real(value);
  if (shape === "Vector" || shape === "Matrix" || shape === "VectorRow") {
    if (!Array.isArray(value)) throw new TypeError("expected an array");
    return value.map(x => mapInput(x, shape === "Matrix" ? "VectorRow" : "", real, shapes));
  }
  if (!value || typeof value !== "object") throw new TypeError("expected a record");
  const record = /** @type {Record<string, unknown>} */ (value);
  return Object.fromEntries(shapes[shape].split(" ").map(field => {
    const [key, kind = ""] = field.split(":");
    return [key, mapInput(record[key], kind, real, shapes)];
  }));
}

/** Evaluate the inventory formula with exact arithmetic. */
function evaluate(/** @type {any} */ tree, /** @type {Record<string, import('./number-forms.js').Ratio>} */ vars) {
  if (typeof tree === "string") return vars[tree];
  if (typeof tree === "number") return { num: BigInt(tree), den: 1n };
  const [op, left, right] = tree;
  const a = evaluate(left, vars), b = evaluate(right, vars);
  switch (op) {
    case "Add": return reduce(a.num * b.den + b.num * a.den, a.den * b.den);
    case "Sub": return reduce(a.num * b.den - b.num * a.den, a.den * b.den);
    case "Mult": return reduce(a.num * b.num, a.den * b.den);
    case "Div": return reduce(a.num * b.den, a.den * b.num);
    default: throw new Error("unsupported exact operation");
  }
}

/** Install generated forms using the existing shape-aware module call. */
export function install(/** @type {Record<string, (...args: any[]) => any>} */ members,
  /** @type {(name: string, args: unknown[], shape: string, single: boolean) => unknown} */ call,
  /** @type {Record<string, string>} */ shapes) {
  for (const [member, name, spec, shape, modes, formula] of /** @type {any[]} */ (inventory)) {
    const fields = spec.split(" ");
    for (const mode of modes) {
      members[member + mode] = (...args) => {
        if (args.length !== fields.length) throw new TypeError("wrong argument count");
        const converted = fields.map((/** @type {string} */ field, /** @type {number} */ i) => {
          const [key, kind = ""] = field.split(":");
          if (["direction", "revs", "right_branch"].includes(key)) {
            if (typeof args[i] !== "number") throw new TypeError("expected numeric selector");
            return args[i];
          }
          return mapInput(args[i], kind, mode === "F32" ? x => {
            if (typeof x !== "number") throw new TypeError("expected a number");
            return Math.fround(x);
          } : formula ? x => { const r = ratio(x); return Number(r.num) / Number(r.den); } : rounded, shapes);
        });
        const answer = call(name, converted, shape, mode === "F32");
        if (mode !== "Ratio" || !formula) return answer;
        const vars = Object.fromEntries(fields.map((/** @type {string} */ key, /** @type {number} */ i) => [key, ratio(args[i])]));
        return evaluate(formula, vars);
      };
    }
  }
}
