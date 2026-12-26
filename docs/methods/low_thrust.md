# Methods of src/low_thrust.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## edelbaum_delta_v

Calculates the total delta-v of a low-thrust change of speed and inclination between circular orbits.

Equation: dv = sqrt((v0 - vf)^2 + 4 v0 vf sin^2(pi di / 4)), which is the form sqrt(v0^2 + vf^2 - 2 v0 vf cos(pi di / 2)). v0 and vf are circular speeds (m/s), di is the plane change in rad.

Steps: test v0, vf above 0 and di in [0, 2]; form the quarter angle pi di / 4; return hypot(v0 - vf, 2 sqrt(v0 vf) sin(quarter)); test the result is finite.

Valid range: v0 and vf finite and above 0; di finite in [0, 2] rad (`InvalidInput`); `NoValue` for a non finite result.

Source. Edelbaum's analysis of low-thrust transfers between circular orbits. No source was read for this row, so the function stays in the gap list.

## edelbaum_start_yaw

Calculates the thrust yaw angle at the start of a low-thrust transfer.

Equation: beta0 = atan2(sin(pi di / 2), v0 / vf - cos(pi di / 2)), in rad.

Steps: test as `edelbaum_delta_v`; form the angle pi di / 2; return atan2 of its sine and (v0 / vf - cosine); test the result is finite.

Valid range: as `edelbaum_delta_v`.

Source. Edelbaum's analysis of low-thrust transfers. No source was read for this row, so the function stays in the gap list.

## constant_acceleration_time

Calculates the burn time of a constant acceleration.

Equation: t = dv / a (s, for dv in m/s and a in m/s^2).

Steps: test dv finite and at least 0, and a finite and above 0; divide; test the result is finite.

Valid range: `InvalidInput` for dv or a out of range; `NoValue` for a non finite result.

Definition. For a constant acceleration a the speed gain is dv = a t, so t = dv / a. This function applies that definition.

## oberth_excess_speed

Calculates the hyperbolic excess speed after a burn at periapsis.

Equation: v_p = sqrt(v_inf^2 + 2 mu / rp); v_inf'^2 = (v_p + dv)^2 - 2 mu / rp. Units m/s, m, and mu in m^3/s^2.

Steps: test v_inf >= 0, dv finite, rp and mu above 0; form the escape speed v_e = sqrt(2 mu / rp) and v_p = hypot(v_inf, v_e); form e = v_inf * (v_inf / (v_p + v_e)) + dv; if e < 0 return `NoValue` (the orbit stays bound); return sqrt(e (v_p + dv + v_e)).

Valid range: v_inf finite and at least 0; dv finite; rp and mu finite and above 0 (`InvalidInput`); `NoValue` when the orbit stays bound or the result is not finite.

Derivation. Start from the energy equation v^2 / 2 - mu / r = v_inf^2 / 2 on the approach hyperbola. At periapsis radius rp this gives v_p^2 = v_inf^2 + v_e^2 with v_e^2 = 2 mu / rp. After the burn the speed at rp is v_p + dv and the energy equation gives v_inf'^2 = (v_p + dv)^2 - v_e^2. Write (v_p + dv)^2 - v_e^2 = (v_p - v_e + dv)(v_p + v_e + dv) and v_p - v_e = (v_p^2 - v_e^2) / (v_p + v_e) = v_inf^2 / (v_p + v_e). Then v_inf'^2 = e (v_p + dv + v_e) with e = v_inf^2 / (v_p + v_e) + dv, which is the form in the code; it avoids the subtraction of close numbers. The result is real when e >= 0.

## ground_track_shift

Calculates the shift of the ground track per orbit.

Equation: shift = -omega P, with P the orbital period (s) and omega the rotation rate (rad/s); the result is an angle in rad.

Steps: test P finite and above 0, and omega finite; return -(omega P); test the result is finite.

Valid range: `InvalidInput` for P or omega out of range; `NoValue` for a non finite result.

Definition. During one period P the body turns by omega P under the orbit, so the next crossing shifts by that angle in the opposite sense. This function applies that definition.

## repeat_ground_track_semi_major_axis

Calculates the semi-major axis of a repeat ground track orbit.

Equation: a = (mu (days / (omega revs))^2)^(1/3), in the length unit of mu.

Steps: test revs and days above 0, omega and mu finite and above 0; convert the two counts to the float type; form the ratio days / (omega revs); return the cube root of mu ratio^2; test the result is finite.

Valid range: `InvalidInput` for revs or days 0 and omega or mu out of range; `NoValue` for a non finite result.

Derivation. A repeat cycle of `revs` orbits equals `days` turns of the body at rate omega in this formula, so revs times the orbit rate n equals days times omega scaled by the same cycle: n = revs omega / days. Kepler's third law n^2 a^3 = mu gives a^3 = mu / n^2 = mu (days / (omega revs))^2. The cube root gives a. The model has no J2 term.
