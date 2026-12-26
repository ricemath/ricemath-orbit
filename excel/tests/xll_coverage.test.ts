import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

// Given the C header and the XLL list files, when a function of the State list is looked up,
// then the XLL folder has it under its C name, or the exception below gives the reason.
const header = readFileSync(
  new URL("../../capi/include/ricemath_orbit.h", import.meta.url),
  "utf8",
);
const xllList = [
  readFileSync(new URL("../../excel-xll/src/udf_list.h", import.meta.url), "utf8"),
  readFileSync(new URL("../../excel-xll/src/udf_list_u.h", import.meta.url), "utf8"),
  readFileSync(new URL("../../excel-xll/src/udf_list_r.h", import.meta.url), "utf8"),
].join("\n");

// Each exception names its reason; "not written yet" is not a reason.
const exceptions: Record<string, string> = {
  sgp4:
    "the C library has no uncertain sgp4 form (no rm_orbit_sgp4_u in capi/include/ricemath_orbit.h) " +
    "and the XLL folder does not offer the sgp4 model (rm_orbit_sgp4_init and rm_orbit_sgp4_propagate are not in excel-xll/src)",
};

// The XLL folder offers a C function when its list has a UDF row for the name or for the name with _u.
function offered(name: string, list: string): boolean {
  return list.includes(`UDF(${name}, `) || list.includes(`UDF(${name}_u, `);
}

function missing(names: string[], list: string): string[] {
  return names.filter((name) => exceptions[name] === undefined && !offered(name, list));
}

const names = [
  "classical_to_equinoctial",
  "equinoctial_to_classical",
  "sgp4",
  "cw_state_transition",
  "cw_propagate",
  "cw_two_impulse",
  "hill_drift_per_orbit",
  "hill_drift_rate",
  "edelbaum_delta_v",
  "edelbaum_start_yaw",
  "constant_acceleration_time",
  "oberth_excess_speed",
  "ground_track_shift",
  "repeat_ground_track_semi_major_axis",
];

await test("the XLL folder offers each named function or gives a reason", (): void => {
  for (const name of names) {
    assert.match(
      header,
      new RegExp(`rm_orbit_${name}[_a-z0-9]*\\(`),
      `${name} is not in the C header`,
    );
  }
  assert.deepEqual(missing(names, xllList), [], "a function is not in excel-xll/src");
  for (const [name, reason] of Object.entries(exceptions)) {
    assert.ok(reason.length > 40, `${name} exception needs a reason`);
  }
});

await test("an XLL list without a named function fails and names it", (): void => {
  const withoutEquinoctial = xllList.replaceAll("UDF(equinoctial_to_classical", "UDF(x_");
  assert.deepEqual(missing(["equinoctial_to_classical"], withoutEquinoctial), [
    "equinoctial_to_classical",
  ]);
});
