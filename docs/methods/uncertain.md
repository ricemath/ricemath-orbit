# Methods of src/uncertain.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## Measured::new

Builds a measured number from a value and a standard deviation.

Equation: none. The result holds (value, std_dev) with std_dev >= 0.

Steps: test that std_dev is finite and at least 0; if so store both numbers, else return `UncertainError::BadStdDev`.

Valid range: any value; std_dev finite and >= 0. NaN or infinite std_dev and a negative std_dev are errors.

Definition. A measured number is a pair of a value and a one-sigma standard deviation; a standard deviation cannot be negative or not finite. This function stores the pair after that test.

## Measured::exact

Builds a measured number with no uncertainty.

Equation: std_dev = 0.

Steps: store the value and the standard deviation 0. No test is made on the value.

Valid range: any value. No error.

Definition. An exact number is a measured number whose standard deviation is 0. This function stores that pair.

## Measured::value

Returns the value of a measured number.

Equation: none; returns the stored value.

Steps: copy the stored value.

Valid range: no error.

Definition. This accessor returns the first member of the pair.

## Measured::std_dev

Returns the standard deviation of a measured number.

Equation: none; returns the stored standard deviation.

Steps: copy the stored standard deviation.

Valid range: no error.

Definition. This accessor returns the second member of the pair.
