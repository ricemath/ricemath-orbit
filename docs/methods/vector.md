# Methods of src/vector.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## add

Adds two 3-vectors.

Equation: c = a + b, c_i = a_i + b_i (units of a and b).

Steps: add the three pairs of components.

Valid range: any finite components; no test is made, and NaN or infinity pass through the arithmetic.

Definition. The sum of two vectors adds the components. This function applies that definition.

## sub

Subtracts one 3-vector from another.

Equation: c = a - b, c_i = a_i - b_i.

Steps: subtract the three pairs of components.

Valid range: any finite components; no test is made, and NaN or infinity pass through the arithmetic.

Definition. The difference of two vectors subtracts the components. This function applies that definition.

## scale

Multiplies a 3-vector by a scalar.

Equation: c = s a, c_i = s a_i.

Steps: multiply each component by s.

Valid range: any finite components; no test is made, and NaN or infinity pass through the arithmetic.

Definition. The product of a scalar and a vector multiplies each component. This function applies that definition.

## dot

Calculates the dot product of two 3-vectors.

Equation: d = a . b = a_x b_x + a_y b_y + a_z b_z (product of the units).

Steps: multiply the pairs of components and add the three products from x to z.

Valid range: any finite components; no test is made, and NaN or infinity pass through the arithmetic.

Definition. The dot product is the sum of the products of the components. This function applies that definition.

## cross

Calculates the cross product of two 3-vectors.

Equation: c = a x b with c_x = a_y b_z - a_z b_y, c_y = a_z b_x - a_x b_z, c_z = a_x b_y - a_y b_x.

Steps: form the three differences of products in that order.

Valid range: any finite components; no test is made, and NaN or infinity pass through the arithmetic.

Definition. The cross product of two vectors in a right-handed frame has the components above. This function applies that definition.

## norm

Calculates the length of a 3-vector without overflow.

Equation: |a| = sqrt(a_x^2 + a_y^2 + a_z^2).

Steps: find m = max(|a_x|, |a_y|, |a_z|); if any component is NaN return NaN; if m is 0 or not finite return m; otherwise divide each component by m, sum the squares, take the square root and multiply by m. The scaling keeps the squares from overflow or underflow.

Valid range: any components. An infinite component gives infinity. No error.

Definition. The Euclidean length of a vector is the square root of the sum of the squares of the components. Dividing by m before squaring and multiplying after gives the same value in exact arithmetic. This function applies that definition.
