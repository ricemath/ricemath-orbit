# Uncertainty scope for orbit

Plain calls retain their signatures and results. This inventory defines the proposed
uncertainty surface; it adds no uncertainty type or library behavior.

All real inputs must be finite. Units follow the caller's consistent length/time system;
angles are radians. Real fields of small records count as real inputs. Array inputs,
text/model helpers and Float helpers are outside this pilot. Integer selectors such as
phasing revolutions stay exact even when the real arguments are in scope.

| Public function | Scope | Input limits or exclusion | Seams or exclusion | Source |
|---|---|---|---|---|
| `anomaly::true_from_eccentric` | in scope | finite angle; 0 <= e < 1; turns retained | No internal branch; smooth including e=0 | [src/anomaly.rs:96](../src/anomaly.rs#L96) |
| `anomaly::eccentric_from_true` | in scope | finite angle; 0 <= e < 1; turns retained | No internal branch; smooth including e=0 | [src/anomaly.rs:140](../src/anomaly.rs#L140) |
| `anomaly::mean_from_eccentric` | in scope | finite E; 0 <= e < 1 | A: E=±1, ten-term residual series | [src/anomaly.rs:185](../src/anomaly.rs#L185) |
| `anomaly::true_from_hyperbolic` | in scope | finite H; e > 1 | No internal branch; asymptote approached only at infinite H | [src/anomaly.rs:233](../src/anomaly.rs#L233) |
| `anomaly::hyperbolic_from_true` | in scope | finite nu; e > 1; abs(nu) < pi and abs(sqrt((e-1)/(e+1))*tan(nu/2)) < 1 | D: hyperbolic asymptote; domain edge | [src/anomaly.rs:279](../src/anomaly.rs#L279) |
| `anomaly::mean_from_hyperbolic` | in scope | finite H; e > 1 | A: H=±1, ten-term residual series | [src/anomaly.rs:331](../src/anomaly.rs#L331) |
| `classical::classical_to_state` | in scope | finite Classical fields; p,mu > 0; e >= 0; 0 <= i <= f64 pi; 1+e*cos(nu)>0; open-conic abs(nu)<pi | No internal branch; D: physical conic boundary | [src/classical.rs:84](../src/classical.rs#L84) |
| `classical::state_to_classical` | out: array fields in State input | array fields in State input | not applicable | [src/classical.rs:171](../src/classical.rs#L171) |
| `classical::classical_to_delaunay` | in scope | finite Classical fields; p,mu > 0; 0 <= e < 1; 0 <= i <= f64 pi | No angle wrap; inherits A through eccentric anomaly | [src/classical.rs:303](../src/classical.rs#L303) |
| `classical::delaunay_to_classical` | in scope | finite fields; L > 0; 0 < G <= L; abs(H) <= G; mu > 0; computed e<1,p>0 | D: action boundaries; abs(H) factorization agrees across H=0; inherits I | [src/classical.rs:376](../src/classical.rs#L376) |
| `classical::flight_path_angle` | in scope | e >= 0; finite nu; 1+e*cos(nu) > 0 | No internal branch; D: conic asymptote domain edge | [src/classical.rs:442](../src/classical.rs#L442) |
| `classical::radius_at_true` | in scope | p > 0; e >= 0; finite nu; 1+e*cos(nu) > 0 | No internal branch; D: conic asymptote domain edge | [src/classical.rs:470](../src/classical.rs#L470) |
| `classical::speed_at_true` | in scope | p,mu > 0; e >= 0; finite nu; 1+e*cos(nu) > 0 | No internal branch; D: conic asymptote domain edge | [src/classical.rs:499](../src/classical.rs#L499) |
| `classical::true_at_radius` | in scope | p,r > 0; e >= 0; abs((p/r-1)/e) <= 1 when e > 0; e=0 requires r=p | R: e=0 circular convention; acos endpoints are domain edges | [src/classical.rs:529](../src/classical.rs#L529) |
| `equinoctial::equinoctial_to_state` | in scope | finite fields; p,mu > 0; 1+f*cos(l)+g*sin(l)>0 | No internal branch; D: zero radial denominator | [src/equinoctial.rs:124](../src/equinoctial.rs#L124) |
| `equinoctial::state_to_equinoctial` | out: array fields in State input | array fields in State input | not applicable | [src/equinoctial.rs:185](../src/equinoctial.rs#L185) |
| `equinoctial::classical_to_equinoctial` | in scope | finite fields; p > 0; e >= 0; 0 <= i <= f64 pi; finite converted fields | W: true longitude [0,2pi); D: retrograde i=pi singularity | [src/equinoctial.rs:270](../src/equinoctial.rs#L270) |
| `equinoctial::equinoctial_to_classical` | in scope | finite fields; p > 0; finite hypot(f,g),hypot(h,k) | V: e=0 sets periapsis longitude=0; h=k=0 sets raan=0; W: angles wrap; no unique derivative at circular/equatorial origin | [src/equinoctial.rs:341](../src/equinoctial.rs#L341) |
| `equinoctial::mean_longitude_from_true` | in scope | finite f,g,longitude; hypot(f,g) < 1 | Q: circular e=0 shortcut, W: [0,2pi) input/output wraps | [src/equinoctial.rs:390](../src/equinoctial.rs#L390) |
| `equinoctial::eccentric_longitude_from_mean` | in scope | finite f,g,longitude; hypot(f,g) < 1 | Q: circular shortcut; W: [0,2pi) wraps; I: safeguarded Newton with 2-epsilon step and 100 iterations | [src/equinoctial.rs:422](../src/equinoctial.rs#L422) |
| `equinoctial::true_longitude_from_mean` | in scope | finite f,g,longitude; hypot(f,g) < 1 | Q: circular shortcut; W: [0,2pi) wrap; inherits I | [src/equinoctial.rs:477](../src/equinoctial.rs#L477) |
| `j2::j2_rates` | in scope | a,mu,r_eq > 0; 0 <= e < 1; 0 <= i <= f64 pi; finite j2 | No internal branch; critical inclinations and j2=0 are smooth | [src/j2.rs:102](../src/j2.rs#L102) |
| `j2::sun_synchronous_inclination` | in scope | a,mu,r_eq > 0; 0 <= e < 1; finite rate,j2; K != 0; abs(-rate/K) <= 1 | D: K=0, acos endpoints; no clamp | [src/j2.rs:161](../src/j2.rs#L161) |
| `j2::nodal_period` | in scope | j2_rates limits; mean_anomaly_dot+argp_dot > 0 | D: rate=0 pole, nonpositive rate returns error | [src/j2.rs:218](../src/j2.rs#L218) |
| `j2::apsidal_period` | in scope | j2_rates limits; abs(argp_dot) > 0 | D: argp_dot=0 pole (including critical inclinations) and absolute-value regimes | [src/j2.rs:261](../src/j2.rs#L261) |
| `j2::sun_synchronous_semi_major_axis` | in scope | 0 <= e < 1; 0 <= i <= f64 pi; mu,r_eq > 0; finite rate,j2; rate != 0; -j2*cos(i)/rate > 0 | D: rate=0 or base<=0; no clamp | [src/j2.rs:304](../src/j2.rs#L304) |
| `kepler::eccentric_from_mean` | in scope | finite M; 0 <= e < 1; finite output | I: e=0, reduced M=0 and ±pi, turn reduction, cubic bracket and safeguarded Newton; inherits A | [src/kepler.rs:137](../src/kepler.rs#L137) |
| `kepler::hyperbolic_from_mean` | in scope | finite M; e > 1; finite output | I: M=0, minimum of linear/cubic/asinh brackets and safeguarded Newton; inherits A | [src/kepler.rs:208](../src/kepler.rs#L208) |
| `kepler::true_from_parabolic_mean` | in scope | finite M; finite intermediate 3*M/2 and output | No internal branch; smooth at M=0 | [src/kepler.rs:264](../src/kepler.rs#L264) |
| `kepler::parabolic_mean_from_true` | in scope | finite nu; abs(nu) < real pi; finite output; f64 PI inside, f32 PI outside | D: ±pi domain edges; absolute value/sign restoration is smooth at zero | [src/kepler.rs:306](../src/kepler.rs#L306) |
| `kepler::true_from_mean` | in scope | finite M; e >= 0; conic-specific M convention | E: e=1 regime changes; inherits I and A | [src/kepler.rs:363](../src/kepler.rs#L363) |
| `kepler::time_of_flight` | in scope | p,mu > 0; e >= 0; finite nu1,nu2; open-conic angles within asymptotes | T: e=1; abs(1-e)=1/64; abs((1-e)/(1+e))*tan(nu/2)^2=1/16; ellipse time wraps at each period; inherits A and I | [src/kepler.rs:487](../src/kepler.rs#L487) |
| `kepler::true_at_time` | in scope | p,mu > 0; e >= 0; finite nu0,dt; open-conic initial angle within asymptotes | W: output ±pi; T: e=1 (continuous physical time); inherits A, I and E with rescaled mean | [src/kepler.rs:544](../src/kepler.rs#L544) |
| `lambert::lambert` | out: array inputs; transfer solver | array inputs; transfer solver | not applicable | [src/lambert.rs:291](../src/lambert.rs#L291) |
| `lambert::lambert_multi` | out: array inputs; transfer solver | array inputs; transfer solver | not applicable | [src/lambert.rs:340](../src/lambert.rs#L340) |
| `lambert::lambert_min_energy` | out: array inputs; transfer solver | array inputs; transfer solver | not applicable | [src/lambert.rs:498](../src/lambert.rs#L498) |
| `lambert::lambert_parabolic_time` | out: array inputs; transfer solver | array inputs; transfer solver | not applicable | [src/lambert.rs:537](../src/lambert.rs#L537) |
| `lambert_izzo::lambert_izzo` | out: array inputs; transfer solver | array inputs; transfer solver | not applicable | [src/lambert_izzo.rs:98](../src/lambert_izzo.rs#L98) |
| `lambert_izzo::lambert_izzo_multi` | out: array inputs; transfer solver | array inputs; transfer solver | not applicable | [src/lambert_izzo.rs:139](../src/lambert_izzo.rs#L139) |
| `maneuver::hohmann` | in scope | r1,r2,mu > 0; finite results | No internal branch; signed burns cross zero smoothly at r1=r2 | [src/maneuver.rs:113](../src/maneuver.rs#L113) |
| `maneuver::bielliptic` | in scope | r1,rb,r2,mu > 0; rb >= max(r1,r2); finite results | D: rb=max(r1,r2) domain edge; signed burns remain smooth | [src/maneuver.rs:178](../src/maneuver.rs#L178) |
| `maneuver::plane_change` | in scope | v >= 0; 0 <= angle <= f64 pi; finite results | No internal branch; angle=0,pi and v=0 are domain edges | [src/maneuver.rs:245](../src/maneuver.rs#L245) |
| `maneuver::combined_plane_change` | in scope | v1,v2 >= 0; 0 <= angle <= f64 pi; finite results | C: angle=0 and v1=v2 gives absolute speed-difference corner | [src/maneuver.rs:291](../src/maneuver.rs#L291) |
| `maneuver::departure_delta_v` | in scope | r,mu > 0; v_inf >= 0; finite results | No internal branch; hypot/rationalized difference smooth at v_inf=0 | [src/maneuver.rs:333](../src/maneuver.rs#L333) |
| `maneuver::phasing` | in scope | r,mu > 0; abs(phase) < f64 tau; integer revs > 0; fraction=-phase/(tau*revs) > -1; gap < 1 | P: phase=0 absolute-value burn corner; fraction=-1 and gap=1 domain edges; revs is exact, never differentiated | [src/maneuver.rs:383](../src/maneuver.rs#L383) |
| `maneuver::rendezvous_phase_angle` | in scope | r1,r2,mu > 0; finite output | No internal branch; zero at r1=r2 is smooth | [src/maneuver.rs:448](../src/maneuver.rs#L448) |
| `propagate::universal_anomaly` | in scope | r0,mu > 0; finite rv0,alpha,dt; bracket/residual representable | U: dt=0; doubling bracket, safeguarded Newton, 2-epsilon step/bracket and 256-epsilon cycle stops; inherits S,L | [src/propagate.rs:227](../src/propagate.rs#L227) |
| `propagate::propagate` | out: array fields in State input | array fields in State input | not applicable | [src/propagate.rs:328](../src/propagate.rs#L328) |
| `propagate::propagate_j2_secular` | in scope | finite Classical fields,dt,j2; p,mu,r_eq > 0; 0 <= e < 1; 0 <= i <= f64 pi | W: raan,argp [0,2pi), nu (-pi,pi]; H: angle reduction changes at abs(angle)>1/epsilon; inherits A,I | [src/propagate.rs:376](../src/propagate.rs#L376) |
| `sgp4::sgp4_init` | out: initialization/model helper with non-real structured input | initialization/model helper with non-real structured input | not applicable | [src/sgp4.rs:156](../src/sgp4.rs#L156) |
| `sgp4::sgp4_propagate` | out: initialization/model helper with non-real structured input | initialization/model helper with non-real structured input | not applicable | [src/sgp4.rs:328](../src/sgp4.rs#L328) |
| `stumpff::stumpff_c2` | in scope | finite psi; finite output; negative overflow about -5.24e5 f64, -9.7e3 f32 | S: psi=±1; no seam at zero | [src/stumpff.rs:79](../src/stumpff.rs#L79) |
| `stumpff::stumpff_c3` | in scope | finite psi; finite output; negative overflow about -5.33e5 f64, -1.07e4 f32 | S: psi=±1; L: sinh overflow fallback | [src/stumpff.rs:131](../src/stumpff.rs#L131) |
| `tle::tle_checksum` | out: text parsing or exact integer checksum | text parsing or exact integer checksum | not applicable | [src/tle.rs:82](../src/tle.rs#L82) |
| `tle::parse_tle` | out: text parsing or exact integer checksum | text parsing or exact integer checksum | not applicable | [src/tle.rs:315](../src/tle.rs#L315) |
| `vector::add` | out: array input/output; vector operation | array input/output; vector operation | not applicable | [src/vector.rs:41](../src/vector.rs#L41) |
| `vector::sub` | out: array input/output; vector operation | array input/output; vector operation | not applicable | [src/vector.rs:78](../src/vector.rs#L78) |
| `vector::scale` | out: array input/output; vector operation | array input/output; vector operation | not applicable | [src/vector.rs:114](../src/vector.rs#L114) |
| `vector::dot` | out: array input/output; vector operation | array input/output; vector operation | not applicable | [src/vector.rs:151](../src/vector.rs#L151) |
| `vector::cross` | out: array input/output; vector operation | array input/output; vector operation | not applicable | [src/vector.rs:188](../src/vector.rs#L188) |
| `vector::norm` | out: array input/output; vector operation | array input/output; vector operation | not applicable | [src/vector.rs:227](../src/vector.rs#L227) |
| `Float::to_f64` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:63](../src/float.rs#L63) |
| `Float::abs` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:71](../src/float.rs#L71) |
| `Float::min` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:79](../src/float.rs#L79) |
| `Float::max` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:87](../src/float.rs#L87) |
| `Float::copysign` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:95](../src/float.rs#L95) |
| `Float::round` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:103](../src/float.rs#L103) |
| `Float::sqrt` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:111](../src/float.rs#L111) |
| `Float::cbrt` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:119](../src/float.rs#L119) |
| `Float::hypot` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:127](../src/float.rs#L127) |
| `Float::exp` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:135](../src/float.rs#L135) |
| `Float::exp_m1` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:143](../src/float.rs#L143) |
| `Float::ln` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:151](../src/float.rs#L151) |
| `Float::ln_1p` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:159](../src/float.rs#L159) |
| `Float::sin` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:167](../src/float.rs#L167) |
| `Float::cos` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:175](../src/float.rs#L175) |
| `Float::tan` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:183](../src/float.rs#L183) |
| `Float::asin` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:191](../src/float.rs#L191) |
| `Float::acos` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:199](../src/float.rs#L199) |
| `Float::atan` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:207](../src/float.rs#L207) |
| `Float::atan2` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:215](../src/float.rs#L215) |
| `Float::sinh` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:223](../src/float.rs#L223) |
| `Float::cosh` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:231](../src/float.rs#L231) |
| `Float::tanh` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:239](../src/float.rs#L239) |
| `Float::asinh` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:247](../src/float.rs#L247) |
| `Float::atanh` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:255](../src/float.rs#L255) |
| `Float::is_nan` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:262](../src/float.rs#L262) |
| `Float::is_finite` | out: floating-point helper; uncertainty plumbing is separate | floating-point helper; uncertainty plumbing is separate | not applicable | [src/float.rs:269](../src/float.rs#L269) |
| `relative::cw_state_transition` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/relative.rs:84](../src/relative.rs#L84) |
| `relative::cw_propagate` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/relative.rs:147](../src/relative.rs#L147) |
| `relative::cw_two_impulse` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/relative.rs:211](../src/relative.rs#L211) |
| `relative::hill_drift_per_orbit` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/relative.rs:294](../src/relative.rs#L294) |
| `relative::hill_drift_rate` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/relative.rs:329](../src/relative.rs#L329) |
| `low_thrust::edelbaum_delta_v` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/low_thrust.rs:62](../src/low_thrust.rs#L62) |
| `low_thrust::edelbaum_start_yaw` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/low_thrust.rs:106](../src/low_thrust.rs#L106) |
| `low_thrust::constant_acceleration_time` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/low_thrust.rs:140](../src/low_thrust.rs#L140) |
| `low_thrust::oberth_excess_speed` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/low_thrust.rs:181](../src/low_thrust.rs#L181) |
| `low_thrust::ground_track_shift` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/low_thrust.rs:228](../src/low_thrust.rs#L228) |
| `three_body::cr3bp_mass_ratio` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/three_body.rs:106](../src/three_body.rs#L106) |
| `three_body::cr3bp_acceleration` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/three_body.rs:140](../src/three_body.rs#L140) |
| `three_body::jacobi_constant` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/three_body.rs:178](../src/three_body.rs#L178) |
| `three_body::lagrange_points` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/three_body.rs:256](../src/three_body.rs#L256) |
| `three_body::cr3bp_angular_rate` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/three_body.rs:344](../src/three_body.rs#L344) |
| `three_body::cr3bp_to_si` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/three_body.rs:372](../src/three_body.rs#L372) |
| `three_body::cr3bp_from_si` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/three_body.rs:408](../src/three_body.rs#L408) |
| `three_body::cr3bp_time_to_si` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/three_body.rs:442](../src/three_body.rs#L442) |
| `three_body::cr3bp_time_from_si` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/three_body.rs:468](../src/three_body.rs#L468) |
| `covariance::state_transition_matrix` | out: the function is itself the first-order propagation of a covariance | the covariance form is the uncertainty rule; no separate `_propagate` form | not applicable | [src/covariance.rs:136](../src/covariance.rs#L136) |
| `covariance::propagate_covariance` | out: the function is itself the first-order propagation of a covariance | the covariance form is the uncertainty rule; no separate `_propagate` form | not applicable | [src/covariance.rs:287](../src/covariance.rs#L287) |
| `covariance::propagate_covariance_with_noise` | out: the function is itself the first-order propagation of a covariance | the covariance form is the uncertainty rule; no separate `_propagate` form | not applicable | [src/covariance.rs:322](../src/covariance.rs#L322) |
| `low_thrust::repeat_ground_track_semi_major_axis` | out: uncertainty form not written yet | uncertainty form not written yet; the first-order rule is left for a later task | not applicable | [src/low_thrust.rs:268](../src/low_thrust.rs#L268) |
| `uncertain_rest::edelbaum_delta_v_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `edelbaum_delta_v`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:24](../src/generated/uncertain_rest.rs#L24) |
| `uncertain_rest::edelbaum_start_yaw_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `edelbaum_start_yaw`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:66](../src/generated/uncertain_rest.rs#L66) |
| `uncertain_rest::constant_acceleration_time_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `constant_acceleration_time`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:108](../src/generated/uncertain_rest.rs#L108) |
| `uncertain_rest::oberth_excess_speed_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `oberth_excess_speed`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:148](../src/generated/uncertain_rest.rs#L148) |
| `uncertain_rest::ground_track_shift_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `ground_track_shift`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:195](../src/generated/uncertain_rest.rs#L195) |
| `uncertain_rest::repeat_ground_track_semi_major_axis_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `repeat_ground_track_semi_major_axis`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:235](../src/generated/uncertain_rest.rs#L235) |
| `uncertain_rest::hill_drift_per_orbit_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `hill_drift_per_orbit`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:282](../src/generated/uncertain_rest.rs#L282) |
| `uncertain_rest::hill_drift_rate_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `hill_drift_rate`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:319](../src/generated/uncertain_rest.rs#L319) |
| `uncertain_rest::cr3bp_mass_ratio_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `cr3bp_mass_ratio`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:359](../src/generated/uncertain_rest.rs#L359) |
| `uncertain_rest::cr3bp_angular_rate_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `cr3bp_angular_rate`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:399](../src/generated/uncertain_rest.rs#L399) |
| `uncertain_rest::cr3bp_time_to_si_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `cr3bp_time_to_si`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:439](../src/generated/uncertain_rest.rs#L439) |
| `uncertain_rest::cr3bp_time_from_si_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `cr3bp_time_from_si`; Rust form only | checked central differences or analytic first derivatives | [src/generated/uncertain_rest.rs:479](../src/generated/uncertain_rest.rs#L479) |
| `uncertain_vectors::add_u` | out: already an uncertainty form | finite results and standard deviations; independent measured components | analytic first-order marginal uncertainties | [method](methods/vector.md#add_u) |
| `uncertain_vectors::sub_u` | out: already an uncertainty form | finite results and standard deviations; independent measured components | analytic first-order marginal uncertainties | [method](methods/vector.md#sub_u) |
| `uncertain_vectors::dot_u` | out: already an uncertainty form | finite results and standard deviations; independent measured components | analytic first-order marginal uncertainties | [method](methods/vector.md#dot_u) |
| `uncertain_vectors::cross_u` | out: already an uncertainty form | finite results and standard deviations; independent measured components | analytic first-order marginal uncertainties | [method](methods/vector.md#cross_u) |
| `uncertain_vectors::norm_u` | out: already an uncertainty form | finite results and standard deviations; independent measured components | zero norm with any uncertain input is unavailable | [method](methods/vector.md#norm_u) |
| `uncertain_vectors::scale_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `scale`; Rust form only | checked central differences or analytic first derivatives | [src/uncertain_vectors_u.rs:65](../src/uncertain_vectors_u.rs#L65) |
| `uncertain_vectors::jacobi_constant_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `jacobi_constant`; Rust form only | checked central differences or analytic first derivatives | [src/uncertain_vectors_u.rs:107](../src/uncertain_vectors_u.rs#L107) |
| `uncertain_vectors::cr3bp_acceleration_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `cr3bp_acceleration`; Rust form only | checked central differences or analytic first derivatives | [src/uncertain_vectors_u.rs:156](../src/uncertain_vectors_u.rs#L156) |
| `uncertain_vectors::cw_propagate_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `cw_propagate`; Rust form only | checked central differences or analytic first derivatives | [src/uncertain_vectors_u.rs:237](../src/uncertain_vectors_u.rs#L237) |
| `uncertain_vectors::cw_two_impulse_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `cw_two_impulse`; Rust form only | checked central differences or analytic first derivatives | [src/uncertain_vectors_u.rs:279](../src/uncertain_vectors_u.rs#L279) |
| `uncertain_vectors::lambert_parabolic_time_u` | out: the C and language forms come with their own task | independent measured inputs; units and domain of `lambert_parabolic_time`; Rust form only | checked central differences or analytic first derivatives | [src/uncertain_vectors_u.rs:323](../src/uncertain_vectors_u.rs#L323) |

## How to read a seam

A step is right-hand value minus left-hand value at the same boundary; slopes
are with respect to the coordinate in the second column, holding other inputs fixed.
Calculations use mpmath at 50 decimal digits and show 15 significant digits.
The typical caller standard deviation is 1e-6 in output units (radians for angles).
For the very large L rows it is 1e-6 relative to the output, shown explicitly.
Following the owner's rule, `corner` means abs(step) <= 0.01*std_dev, including
smooth joins; it does not assert that the two slopes differ. `jump` exceeds that
threshold. A caller with a different standard deviation must classify again.

The numbers are mathematical formula limits, before rounding in f32 or f64.
Rounding of every arithmetic operation is not itself an additional physical seam.
No lookup tables or result clamps occur in the in-scope functions. Validation
failures are domain boundaries, not a numeric value on the rejected side.

| Seam | Coordinate and fixed inputs | Left value | Right value | Step | Left slope | Right slope | Typical std_dev | Result |
|---|---|---|---|---|---|---|---|---|
| A elliptic | anomaly=-1; e=0.4 | -0.663411606076841 | -0.663411606076841 | 1.54469295709534e-23 | 0.783879077652744 | 0.783879077652744 | 1e-6 | corner |
| A elliptic | anomaly=1; e=0.4 | 0.663411606076841 | 0.663411606076841 | 1.54469295709534e-23 | 0.783879077652744 | 0.783879077652744 | 1e-6 | corner |
| A hyperbolic | anomaly=-1; e=1.5 | -0.762801790465702 | -0.762801790465702 | 5.8119394738906e-23 | 1.31462095222287 | 1.31462095222287 | 1e-6 | corner |
| A hyperbolic | anomaly=1; e=1.5 | 0.762801790465702 | 0.762801790465702 | 5.8119394738906e-23 | 1.31462095222287 | 1.31462095222287 | 1e-6 | corner |
| S c2 | psi=-1 | 0.543080634815244 | 0.543080634815244 | -3.28366302847926e-30 | -0.0445199620066569 | -0.0445199620066569 | 1e-6 | corner |
| S c2 | psi=1 | 0.45969769413186 | 0.45969769413186 | -3.27612304644731e-30 | -0.038962201727912 | -0.038962201727912 | 1e-6 | corner |
| S c3 | psi=-1 | 0.175201193643801 | 0.175201193643801 | -1.13221356628837e-31 | -0.0087385269419197 | -0.0087385269419197 | 1e-6 | corner |
| S c3 | psi=1 | 0.158529015192103 | 0.158529015192103 | -1.12978131426975e-31 | -0.0079446757222251 | -0.0079446757222251 | 1e-6 | corner |
| L c3 | s=sqrt(-psi)=89.4159862326283 (f32) | 4.75985700544249e+32 | 4.75985700544249e+32 | 0.000125074754148217 | 4.60015881703156e+32 | 4.60015881703156e+32 | 4.75985700544249e+26 | corner |
| L c3 | s=sqrt(-psi)=710.475860073944 (f64) | 5.01265229489112e+299 | 5.01265229489112e+299 | 1.98107695991016e-6 | 4.99148625994222e+299 | 4.99148625994222e+299 | 5.01265229489112e+293 | corner |
| C combined burn | v1=2, v2=2+x, angle=0; x=0 | 0.0 | 0.0 | 0.0 | -1.0 | 1.0 | 1e-6 | corner |
| P phasing burn | r=mu=revs=1; phase=0 | 0.0 | 0.0 | 0.0 | -0.0530516476972984 | 0.0530516476972984 | 1e-6 | corner |
| W signed angle | unwrapped angle=pi | 3.14159265358979 | -3.14159265358979 | -6.28318530717959 | 1.0 | 1.0 | 1e-6 | jump |
| W positive angle | unwrapped angle=2pi | 6.28318530717959 | 0.0 | -6.28318530717959 | 1.0 | 1.0 | 1e-6 | jump |
| E fixed M | e=1, M=0.5: left / point / right | 3.14159265358979 | 0.872521478163151 / 3.14159265358979 | point excursion -2.26907117542664 | +infinity | -infinity | 1e-6 | jump at point |
| R circular inverse | p=r=2, e=0; vary r at fixed e=0 | error | 0 only at r=p | undefined | undefined | undefined | 1e-6 | singular domain |
| I elliptic root | M=0, e=0.4 | 0.0 | 0.0 | 0.0 | 1.66666666666667 | 1.66666666666667 | 1e-6 | corner |
| I hyperbolic root | M=0, e=1.5 | 0.0 | 0.0 | 0.0 | 2.0 | 2.0 | 1e-6 | corner |
| U universal root | dt=0; r0=2, mu=1, rv0=0.1, alpha=0.4 | 0.0 | 0.0 | 0.0 | 0.5 | 0.5 | 1e-6 | corner |
| Q circular longitude | f=g=0, longitude=1; vary longitude | 1.0 | 1.0 | 0.0 | 1.0 | 1.0 | 1e-6 | corner |
| T eccentricity switch | e=0.984375; nu=1; p=mu=1 | 0.304561635914489 | 0.304561635914489 | -2.30157413036743e-264 | -0.274042457782496 | -0.274042457782496 | 1e-6 | corner |
| T series ratio switch | nu=2.45945020140255; e=0.984375; p=mu=1 | 4.89444916825438 | 4.89444916825438 | 2.3217787907483e-120 | 17.9691170731822 | 17.9691170731822 | 1e-6 | corner |
| T eccentricity switch | e=1.015625; nu=1; p=mu=1 | 0.296176878106305 | 0.296176878106305 | 4.697635369932e-265 | -0.262689791996617 | -0.262689791996617 | 1e-6 | corner |
| T series ratio switch | nu=2.46436082596915; e=1.015625; p=mu=1 | 5.51803450624037 | 5.51803450624037 | 2.6063147397076e-120 | 23.0003271705093 | 23.0003271705093 | 1e-6 | corner |
| T parabolic limit | e=1; nu=1; p=mu=1 | 0.300324914437173 | 0.300324914437173 | 0.0 | -0.268285314447202 | -0.268285314447202 | 1e-6 | corner |
| H angle reduction | angle=2^23 (f32) | 2.5 | 2.69460822024969 | 0.194608220249695 | 1.0 | 1.0 | 1e-6 | jump |
| H angle reduction | angle=2^52 (f64) | 2.5 | 2.07777121530127 | -0.42222878469873 | 1.0 | 1.0 | 1e-6 | jump |

## The seam rule in the Rust core

Let u be the standard deviation of the output and s the step of the value at the seam,
both found at run time. When the interval of an input reaches a seam, the code finds the
gradient on each side (for several near seams, for each combination of sides) and takes the
combination with the largest standard deviation.
If s <= 0.01 u (a corner), s is added to the standard deviation and the chosen gradient
is scaled by (u + s)/u. A later correlated calculation then gets the same deviation.
If s > 0.01 u (a jump), only the outputs that this seam changes are unavailable.
The other outputs of the same call keep their values.
The code is `seam_gradient` in `src/uncertain.rs`. It is used by `combined_plane_change`
(C row), `phasing` (P row) and the wrap of the equinoctial longitudes (W row).
The seams of the other functions (`kepler_u`, `conic_u` and the rest) still use their own
checks. The C, Go and other ports do not have the rule yet.

## Inherited and parameterized seams

A uses exactly the ten terms through anomaly power 21 in src/anomaly.rs.
S uses exactly the 13 terms through psi power 12 in src/stumpff.rs. Their tiny
nonzero steps are truncation effects, not a discontinuity of the full defining functions.
An inverse solver inherits A: its root step is approximately minus the residual step
divided by dM/dE=1-e*cos(E) or dM/dH=e*cosh(H)-1; its slopes are the reciprocals.
At the representative e values above the denominators at anomaly=1 are
0.783879077652744 and 1.31462095222287.

I bracket minima, cubic starting guesses, midpoint/Newton selection and convergence
stops change the route to the same unique root. In exact arithmetic their step is zero
and both slopes equal the implicit derivative. At reduced M=±pi the elliptic derivative
is 1/(1+e); at e=0 it is 1. Complete turns retain the value, so turn reduction itself
has zero step. A solver can instead return NoConvergence at its iteration limit.
U has dchi/ddt=sqrt(mu)/r at the solution, hence 0.5 in the row above. S and L
are inherited through psi=alpha*chi^2. These roots are corners by the stated rule
when their inherited truncation step is below the caller's 1% threshold.

T uses a near-parabolic time series when 0<abs(1-e)<=1/64 and
abs((1-e)/(1+e))*tan(nu/2)^2<=1/16. The series stops at unchanged sum or 100 terms.
The series and conic expression are the same time integral in the infinite-sum limit;
the finite 100-term truncation step and representative slopes are in the T rows.

W has step -2*pi for increasing angle across each wrap (repeat at every full turn).
For a composed angular map both slopes multiply by its local derivative. For time
of flight, replace 2*pi with the orbital period: at nu2=nu1 the left time is one
period and the right time is zero. With p=mu=1,e=0 the step is -2*pi and both
slopes dt/dnu2 are 1, exactly the W row. Unwrap before linear uncertainty propagation.

E is a special hazard: the point e=1 uses Barker mean anomaly, whereas the adjacent
regimes use elliptic/hyperbolic means. At fixed M=0.5 both neighboring limits are pi
but the point value differs. No single continuous uncertainty model crosses this input
convention. At fixed physical time with fixed p, e=1 is continuous instead (T).

V has path-dependent coordinate limits at e=hypot(f,g)=0 and at h=k=0. For example,
approach (f,g)=(0,0) along positive f: periapsis longitude is 0; along positive g:
it is pi/2. Along either ray its radial slope is 0; between paths the angle step is
pi/2, a jump for std_dev=1e-6 rad. No unique gradient exists at the origin.
At h=k=0 the same two rays give raan 0 and pi/2 with radial slopes 0. Wrapped
argp and nu inherit these convention changes. Physical Cartesian states stay regular.

D is a domain edge: nonpositive dimensions, e outside its conic interval, unreachable
radius, retrograde equinoctial pole, hyperbolic/parabolic asymptote, zero secular
rate or nonfinite output. One side has an error, so a numeric step and two slopes
do not exist and the corner/jump rule does not apply. At acos endpoints the valid
side slope diverges; at conic radius and period poles the value diverges too.

H switches secular angle reduction at 1/epsilon: 2^23 for f32 and 2^52 for f64.
The H rows include represented tau and rounded multiply/subtract on the left;
the right uses high-precision trigonometric reduction. Both slopes are 1 away
from wraps, but the finite constant error makes a measurable step here.
At these enormous angles finite-precision subtraction is no longer a small-angle
uncertainty model; retain turns separately. Wraps remain W jumps.

## Reproduction

Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py` using only local
source formulas and mpmath 1.3.0, 50 digits. No external source text was read.
The generator never calls the crate. `tests/plain_api_unchanged.rs` checks the table
against public modules and the re-exported Float trait.


For time_of_flight with nu2<nu1, the ellipse selects a forward full-turn arrival.
As e approaches 1 from below that time diverges with the period, while the
parabolic/hyperbolic signed time is finite and negative: an unbounded regime jump.
The finite T rows describe forward nonwrapping arcs from nu1=0 to nu2>0.

## C entry points

The C status return is exact. Scope applies to the numeric output and
real inputs of the matching Rust function; pointers do not change that scope.

| Public C function | Scope | Corresponding Rust operation or exclusion |
|---|---|---|
| `rm_orbit_error_kind` | out: exact helper | status or version helper |
| `rm_orbit_error_kind_name` | out: exact helper | status or version helper |
| `rm_orbit_version` | out: exact helper | status or version helper |
| `rm_orbit_true_from_eccentric` | in scope | anomaly::true_from_eccentric |
| `rm_orbit_true_from_eccentric_f32` | in scope | anomaly::true_from_eccentric |
| `rm_orbit_eccentric_from_true` | in scope | anomaly::eccentric_from_true |
| `rm_orbit_eccentric_from_true_f32` | in scope | anomaly::eccentric_from_true |
| `rm_orbit_mean_from_eccentric` | in scope | anomaly::mean_from_eccentric |
| `rm_orbit_mean_from_eccentric_f32` | in scope | anomaly::mean_from_eccentric |
| `rm_orbit_true_from_hyperbolic` | in scope | anomaly::true_from_hyperbolic |
| `rm_orbit_true_from_hyperbolic_f32` | in scope | anomaly::true_from_hyperbolic |
| `rm_orbit_hyperbolic_from_true` | in scope | anomaly::hyperbolic_from_true |
| `rm_orbit_hyperbolic_from_true_f32` | in scope | anomaly::hyperbolic_from_true |
| `rm_orbit_mean_from_hyperbolic` | in scope | anomaly::mean_from_hyperbolic |
| `rm_orbit_mean_from_hyperbolic_f32` | in scope | anomaly::mean_from_hyperbolic |
| `rm_orbit_eccentric_from_mean` | in scope | kepler::eccentric_from_mean |
| `rm_orbit_eccentric_from_mean_f32` | in scope | kepler::eccentric_from_mean |
| `rm_orbit_hyperbolic_from_mean` | in scope | kepler::hyperbolic_from_mean |
| `rm_orbit_hyperbolic_from_mean_f32` | in scope | kepler::hyperbolic_from_mean |
| `rm_orbit_true_from_parabolic_mean` | in scope | kepler::true_from_parabolic_mean |
| `rm_orbit_true_from_parabolic_mean_f32` | in scope | kepler::true_from_parabolic_mean |
| `rm_orbit_parabolic_mean_from_true` | in scope | kepler::parabolic_mean_from_true |
| `rm_orbit_parabolic_mean_from_true_f32` | in scope | kepler::parabolic_mean_from_true |
| `rm_orbit_true_from_mean` | in scope | kepler::true_from_mean |
| `rm_orbit_true_from_mean_f32` | in scope | kepler::true_from_mean |
| `rm_orbit_stumpff_c2` | in scope | stumpff::stumpff_c2 |
| `rm_orbit_stumpff_c2_f32` | in scope | stumpff::stumpff_c2 |
| `rm_orbit_stumpff_c3` | in scope | stumpff::stumpff_c3 |
| `rm_orbit_stumpff_c3_f32` | in scope | stumpff::stumpff_c3 |
| `rm_orbit_classical_to_state` | in scope | classical::classical_to_state |
| `rm_orbit_classical_to_state_f32` | in scope | classical::classical_to_state |
| `rm_orbit_state_to_classical` | out: array fields in State input | classical::state_to_classical |
| `rm_orbit_state_to_classical_f32` | out: array fields in State input | classical::state_to_classical |
| `rm_orbit_equinoctial_to_state` | in scope | equinoctial::equinoctial_to_state |
| `rm_orbit_equinoctial_to_state_f32` | in scope | equinoctial::equinoctial_to_state |
| `rm_orbit_state_to_equinoctial` | out: array fields in State input | equinoctial::state_to_equinoctial |
| `rm_orbit_state_to_equinoctial_f32` | out: array fields in State input | equinoctial::state_to_equinoctial |
| `rm_orbit_classical_to_equinoctial` | in scope | equinoctial::classical_to_equinoctial |
| `rm_orbit_classical_to_equinoctial_f32` | in scope | equinoctial::classical_to_equinoctial |
| `rm_orbit_equinoctial_to_classical` | in scope | equinoctial::equinoctial_to_classical |
| `rm_orbit_equinoctial_to_classical_f32` | in scope | equinoctial::equinoctial_to_classical |
| `rm_orbit_propagate` | out: array fields in State input | propagate::propagate |
| `rm_orbit_propagate_f32` | out: array fields in State input | propagate::propagate |
| `rm_orbit_j2_rates` | in scope | j2::j2_rates |
| `rm_orbit_j2_rates_f32` | in scope | j2::j2_rates |
| `rm_orbit_hohmann` | in scope | maneuver::hohmann |
| `rm_orbit_hohmann_f32` | in scope | maneuver::hohmann |
| `rm_orbit_bielliptic` | in scope | maneuver::bielliptic |
| `rm_orbit_bielliptic_f32` | in scope | maneuver::bielliptic |
| `rm_orbit_plane_change` | in scope | maneuver::plane_change |
| `rm_orbit_plane_change_f32` | in scope | maneuver::plane_change |
| `rm_orbit_combined_plane_change` | in scope | maneuver::combined_plane_change |
| `rm_orbit_combined_plane_change_f32` | in scope | maneuver::combined_plane_change |
| `rm_orbit_universal_anomaly` | in scope | propagate::universal_anomaly |
| `rm_orbit_universal_anomaly_f32` | in scope | propagate::universal_anomaly |
| `rm_orbit_sun_synchronous_inclination` | in scope | j2::sun_synchronous_inclination |
| `rm_orbit_sun_synchronous_inclination_f32` | in scope | j2::sun_synchronous_inclination |
| `rm_orbit_lambert` | out: array inputs; transfer solver | lambert::lambert |
| `rm_orbit_lambert_f32` | out: array inputs; transfer solver | lambert::lambert |
| `rm_orbit_nodal_period` | in scope | j2::nodal_period |
| `rm_orbit_nodal_period_f32` | in scope | j2::nodal_period |
| `rm_orbit_apsidal_period` | in scope | j2::apsidal_period |
| `rm_orbit_apsidal_period_f32` | in scope | j2::apsidal_period |
| `rm_orbit_sun_synchronous_semi_major_axis` | in scope | j2::sun_synchronous_semi_major_axis |
| `rm_orbit_sun_synchronous_semi_major_axis_f32` | in scope | j2::sun_synchronous_semi_major_axis |
| `rm_orbit_time_of_flight` | in scope | kepler::time_of_flight |
| `rm_orbit_time_of_flight_f32` | in scope | kepler::time_of_flight |
| `rm_orbit_true_at_time` | in scope | kepler::true_at_time |
| `rm_orbit_true_at_time_f32` | in scope | kepler::true_at_time |
| `rm_orbit_departure_delta_v` | in scope | maneuver::departure_delta_v |
| `rm_orbit_departure_delta_v_f32` | in scope | maneuver::departure_delta_v |
| `rm_orbit_rendezvous_phase_angle` | in scope | maneuver::rendezvous_phase_angle |
| `rm_orbit_rendezvous_phase_angle_f32` | in scope | maneuver::rendezvous_phase_angle |
| `rm_orbit_phasing` | in scope | maneuver::phasing |
| `rm_orbit_phasing_f32` | in scope | maneuver::phasing |
| `rm_orbit_flight_path_angle` | in scope | classical::flight_path_angle |
| `rm_orbit_flight_path_angle_f32` | in scope | classical::flight_path_angle |
| `rm_orbit_radius_at_true` | in scope | classical::radius_at_true |
| `rm_orbit_radius_at_true_f32` | in scope | classical::radius_at_true |
| `rm_orbit_speed_at_true` | in scope | classical::speed_at_true |
| `rm_orbit_speed_at_true_f32` | in scope | classical::speed_at_true |
| `rm_orbit_true_at_radius` | in scope | classical::true_at_radius |
| `rm_orbit_true_at_radius_f32` | in scope | classical::true_at_radius |
| `rm_orbit_mean_longitude_from_true` | in scope | equinoctial::mean_longitude_from_true |
| `rm_orbit_mean_longitude_from_true_f32` | in scope | equinoctial::mean_longitude_from_true |
| `rm_orbit_eccentric_longitude_from_mean` | in scope | equinoctial::eccentric_longitude_from_mean |
| `rm_orbit_eccentric_longitude_from_mean_f32` | in scope | equinoctial::eccentric_longitude_from_mean |
| `rm_orbit_true_longitude_from_mean` | in scope | equinoctial::true_longitude_from_mean |
| `rm_orbit_true_longitude_from_mean_f32` | in scope | equinoctial::true_longitude_from_mean |
| `rm_orbit_propagate_j2_secular` | in scope | propagate::propagate_j2_secular |
| `rm_orbit_propagate_j2_secular_f32` | in scope | propagate::propagate_j2_secular |
| `rm_orbit_add` | out: array input/output; vector operation | vector::add |
| `rm_orbit_add_f32` | out: array input/output; vector operation | vector::add |
| `rm_orbit_sub` | out: array input/output; vector operation | vector::sub |
| `rm_orbit_sub_f32` | out: array input/output; vector operation | vector::sub |
| `rm_orbit_scale` | out: array input/output; vector operation | vector::scale |
| `rm_orbit_scale_f32` | out: array input/output; vector operation | vector::scale |
| `rm_orbit_dot` | out: array input/output; vector operation | vector::dot |
| `rm_orbit_dot_f32` | out: array input/output; vector operation | vector::dot |
| `rm_orbit_cross` | out: array input/output; vector operation | vector::cross |
| `rm_orbit_cross_f32` | out: array input/output; vector operation | vector::cross |
| `rm_orbit_norm` | out: array input/output; vector operation | vector::norm |
| `rm_orbit_norm_f32` | out: array input/output; vector operation | vector::norm |
| `rm_orbit_classical_to_delaunay` | in scope | classical::classical_to_delaunay |
| `rm_orbit_classical_to_delaunay_f32` | in scope | classical::classical_to_delaunay |
| `rm_orbit_delaunay_to_classical` | in scope | classical::delaunay_to_classical |
| `rm_orbit_delaunay_to_classical_f32` | in scope | classical::delaunay_to_classical |
| `rm_orbit_lambert_multi` | out: array inputs; transfer solver | lambert::lambert_multi |
| `rm_orbit_lambert_multi_f32` | out: array inputs; transfer solver | lambert::lambert_multi |
| `rm_orbit_lambert_izzo` | out: array inputs; transfer solver | lambert_izzo::lambert_izzo |
| `rm_orbit_lambert_izzo_f32` | out: array inputs; transfer solver | lambert_izzo::lambert_izzo |
| `rm_orbit_lambert_izzo_multi` | out: array inputs; transfer solver | lambert_izzo::lambert_izzo_multi |
| `rm_orbit_lambert_izzo_multi_f32` | out: array inputs; transfer solver | lambert_izzo::lambert_izzo_multi |
| `rm_orbit_lambert_min_energy` | out: array inputs; transfer solver | lambert::lambert_min_energy |
| `rm_orbit_lambert_min_energy_f32` | out: array inputs; transfer solver | lambert::lambert_min_energy |
| `rm_orbit_lambert_parabolic_time` | out: array inputs; transfer solver | lambert::lambert_parabolic_time |
| `rm_orbit_lambert_parabolic_time_f32` | out: array inputs; transfer solver | lambert::lambert_parabolic_time |
## Ada coverage check

`tests/ada_uncertainty_coverage.rs` (run by `tools/gate.sh`) reads `capi/include/ricemath_orbit_uncertain.h`
and fails when a function with a `_u` or `_propagate` form has no same-name overload in the Measured
packages of `ada/src/`. No gap is open: the ten forms that were missing (`bielliptic`,
`classical_to_delaunay`, `classical_to_state`, `delaunay_to_classical`, `equinoctial_to_state`,
`propagate_j2_secular`, `time_of_flight`, `true_at_time`, `true_from_mean`, `universal_anomaly`) are in
`Ricemath_Orbit.Measured_Extra`. The anomaly-time forms and `propagate_j2_secular` give a gradient for
`e < 1` only; for `e >= 1` they return an Invalid_Input error named `e`. The exception list of the test is empty.

## Caller-buffer table forms

| Public function | Scope | Input limits or exclusion | Seams or exclusion | Source |
|---|---|---|---|---|
| `batch::eccentric_from_mean_batch` | out: array inputs and caller-owned results | f64 columns inherit scalar limits | scalar row errors become NaN; first failure returned | [Batch methods](methods/batch.md) |
| `batch::true_from_mean_batch` | out: array inputs and caller-owned results | f64 columns inherit scalar limits | scalar row errors become NaN; first failure returned | [Batch methods](methods/batch.md) |
| `batch::stumpff_c2_batch` | out: array inputs and caller-owned results | f64 columns inherit scalar limits | scalar row errors become NaN; first failure returned | [Batch methods](methods/batch.md) |
| `batch::cr3bp_angular_rate_batch` | out: array inputs and caller-owned results | f64 columns inherit scalar limits | scalar row errors become NaN; first failure returned | [Batch methods](methods/batch.md) |
