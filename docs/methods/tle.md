# Methods of src/tle.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## tle_checksum

Calculates the checksum digit of one line of a two-line element set.

Equation: checksum = (sum of the digits + the number of minus signs) mod 10; every other character counts 0.

Steps: go over the first 68 characters of the line; add a digit's value and 1 for each '-'; return the sum modulo 10.

Valid range: any line of text; the function does not check the length. Errors: none.

Source: the layout and the checksum rule of the element set as the revised Spacetrack report describes them.

## parse_tle

Parses the two lines of an element set into a `Tle` record (f64, no allocation).

Equation: implied decimal fields = sign * 0.DDDDD * 10^exponent; eccentricity = DDDDDDD / 10^7; a two-digit year below 57 is 20xx, else 19xx.

Steps: check that each line has 69 ASCII characters and the right line number, that both lines carry the same satellite number, and that the checksum of each line is right; read the fixed columns of each field; convert the implied-decimal fields; check the ranges (inclination 0 to 180 degrees; node, perigee and anomaly 0 up to 360; eccentricity 0 up to 1; mean motion above 0; epoch day 1 up to 367).

Valid range: as above. Errors: the error names the first bad field.

Source: the layout of the element set as the revised Spacetrack report describes it.
