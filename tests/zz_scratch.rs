//! scratch
use ricemath_orbit::{low_thrust::*, relative::*};

#[test]
fn scratch() -> Result<(), ricemath_orbit::Error> {
    {
        let m = cw_state_transition(0.00113_f64, 1700.0)?;
        println!("{:?}", m[0]);
    }
    {
        let (r, v) = cw_propagate([100.0_f64, -250.0, 40.0], [0.2, -0.1, 0.05], 0.00113, 1700.0)?;
        println!("{r:?} {v:?}");
    }
    {
        let (dv1, dv2) = cw_two_impulse([100.0_f64, -250.0, 40.0], [0.2, -0.1, 0.05], 0.00113, 1700.0)?;
        println!("{dv1:?} {dv2:?}");
    }
    {
        let drift = hill_drift_per_orbit(10.0_f64)?;
        println!("{drift:?}");
    }
    {
        let rate = hill_drift_rate(0.00113_f64, 10.0)?;
        println!("{rate:?}");
    }
    {
        let dv = edelbaum_delta_v(7.726_f64, 3.0747, 0.497_418_836_818_383_9)?;
        println!("{dv:?}");
    }
    {
        let yaw = edelbaum_start_yaw(7.726_f64, 3.0747, 0.497_418_836_818_383_9)?;
        println!("{yaw:?}");
    }
    {
        let t = constant_acceleration_time(5.95_f64, 0.000_1)?;
        println!("{t:?}");
    }
    {
        let mu = 398_600.441_8_f64;
        let v = oberth_excess_speed(0.0_f64, 1.0, 7000.0, mu)?;
        println!("{v:?}");
    }
    {
        let shift = ground_track_shift(5400.0_f64, 7.292_115_9e-5)?;
        println!("{shift:?}");
    }
    {
        let mu = 398_600.441_8_f64;
        let a = repeat_ground_track_semi_major_axis(15, 1, 7.292_115_9e-5_f64, mu)?;
        println!("{a:?}");
    }
    Ok(())
}
