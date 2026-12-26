# Methods of src/sgp4.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## sgp4_init

Builds the immutable SGP4 model from a parsed element set and a gravity constant set.

Steps: take the mean elements from the `Tle` (the angles in radians, mean motion in radians per minute); recover the un-Kozai mean motion and the semi-major axis from the Brouwer mean motion with the J2 correction; reject a recovered period of 225 minutes or more (deep space, SDP4, is not supported); form the drag and secular coefficients (C1 to C5, D2 to D4 and the rate terms for the node, the periapsis and the mean anomaly) and the long-period J3 terms; return the model with `Sgp4Error` for a bad element set. ndot and nddot are not used.

Valid range: near-Earth orbits (period below 225 minutes); WGS-72 (default) or WGS-84 constants. Errors: the named `Sgp4Error` values; no state is returned on error.

Source: Spacetrack Report No. 3 and the revised report of Vallado, Crawford, Hujsak and Kelso (2006); the equations are those of the near-Earth branch.

## sgp4_propagate

Calculates the TEME position (km) and velocity (km/s) at a time given in minutes from the epoch of the model.

Steps: advance the mean anomaly, the node and the periapsis with the secular gravity terms; apply the secular drag terms to the mean motion and the eccentricity; add the long-period J3 terms; solve the generalized Kepler equation for the eccentric longitude (Newton steps); form the short-period J2 terms; rotate from the orbit frame to TEME of date; scale to km and km/s. Minutes can be positive or negative.

Valid range: the state of a near-Earth model; errors are the named `Sgp4Error` values (for example a decayed orbit); no state is returned on error.

Source: Spacetrack Report No. 3 and the revised report of Vallado et al. (2006); the equations are those of the near-Earth branch.
