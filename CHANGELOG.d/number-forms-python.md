- Add generated Python number-form dispatch: integers and fractions use checked C ratio forms,
  exact results return `Fraction`, and NumPy single inputs select native single precision without
  importing NumPy. Preserve plain float bits and the existing `_f32` names; document aggregate limits.
