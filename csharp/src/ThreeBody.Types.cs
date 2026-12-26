namespace RiceMath.Orbit;

/// <summary>The C struct lagrange as a value.</summary>
public readonly record struct Lagrange(Vector L1, Vector L2, Vector L3, Vector L4, Vector L5);

/// <summary>A 6 by 6 matrix in double precision, 36 numbers row by row.</summary>
public readonly record struct Matrix6(double[] Values)
{
    /// <summary>Gets the element of a row and a column, each from 0 to 5.</summary>
    public double this[int row, int column] => Values[(row * 6) + column];
}

/// <summary>The C struct lagrange_f32 as a value.</summary>
public readonly record struct LagrangeF32(VectorF32 L1, VectorF32 L2, VectorF32 L3, VectorF32 L4, VectorF32 L5);

/// <summary>A 6 by 6 matrix in float precision, 36 numbers row by row.</summary>
public readonly record struct Matrix6F32(float[] Values)
{
    /// <summary>Gets the element of a row and a column, each from 0 to 5.</summary>
    public float this[int row, int column] => Values[(row * 6) + column];
}
