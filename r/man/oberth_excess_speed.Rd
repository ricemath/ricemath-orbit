\name{oberth_excess_speed}
\alias{oberth_excess_speed}
\alias{oberth_excess_speed_f32}
\title{Gives the speed that is left far away after a burn near a planet}
\description{Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

The function \code{oberth_excess_speed_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
oberth_excess_speed(v_inf, dv, rp, mu)
oberth_excess_speed_f32(v_inf, dv, rp, mu)
}
\arguments{
\item{v_inf}{speed far away before the burn in \code{L/t}; finite and at least zero.}
\item{dv}{burn along the velocity in \code{L/t}; finite, negative for a braking burn.}
\item{rp}{radius of the lowest point in \code{L}; finite and greater than zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{The speed far away after the burn in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, the path stays closed after the burn, or the result is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
