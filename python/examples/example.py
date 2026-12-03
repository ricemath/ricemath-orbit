"""Python version of capi/examples/example.c; values use km and s except Lambert."""

import sys

import ricemath_orbit as orbit


def show(label: str, values: tuple[float, ...]) -> None:
    """Write one line of numbers in the C example format."""
    sys.stdout.write(f"{label}: " + " ".join(f"{v:.15g}" for v in values) + "\n")


def main() -> int:
    """Run the same calls as the C example and write the same lines."""
    mu = 398600.4418
    elements = (7000.0, 0.1, 0.5, 1.0, 2.0, 0.3)
    sys.stdout.write(f"true_from_mean: {orbit.true_from_mean(1.0, 0.3):.15g}\n")
    sys.stdout.write(f"true_from_mean_f32: {orbit.true_from_mean_f32(1.0, 0.3):.6g}\n")
    state = orbit.classical_to_state(elements, mu)
    show("classical_to_state r", state[:3])
    show("classical_to_state v", state[3:])
    nxt = orbit.propagate(state, 600.0, mu)
    show("propagate r", nxt[:3])
    show("propagate v", nxt[3:])
    transfer = orbit.hohmann(7000.0, 42164.0, mu)
    show("hohmann", (transfer.dv1, transfer.dv2, transfer.tof))
    velocities = orbit.lambert((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), 1.0, 1.0, orbit.Direction.PROGRADE)
    show("lambert v1", velocities[:3])
    show("lambert v2", velocities[3:])
    try:
        orbit.eccentric_from_true(1.0, 1.0)
    except orbit.OrbitError as error:
        sys.stdout.write(
            f"eccentric_from_true error: code={error.status} kind={error.kind}"
            f" name={error.kind_name} position={error.position} field={error.name}\n"
        )
        return 0 if error.status == 513 else 1
    return 1


if __name__ == "__main__":
    sys.exit(main())
