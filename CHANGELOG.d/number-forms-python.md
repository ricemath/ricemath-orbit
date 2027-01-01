- Add generated Python number-form dispatch: integers and fractions use checked C ratio forms,
  exact results return `Fraction`, and NumPy single inputs select native single precision without
  importing NumPy. Preserve plain float bits and the existing `_f32` names; document aggregate limits.
- Keep the plain Python overload first, make measured fallbacks compatible with it, and check the number-form generator and tests with Pyright.
