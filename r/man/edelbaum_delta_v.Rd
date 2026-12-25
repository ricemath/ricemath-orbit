\name{edelbaum_delta_v}
\alias{edelbaum_delta_v}
\alias{edelbaum_delta_v_f32}
\title{Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane}
\description{Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

The function \code{edelbaum_delta_v_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
edelbaum_delta_v(v0, vf, di)
edelbaum_delta_v_f32(v0, vf, di)
}
\arguments{
\item{v0}{speed on the start circular orbit in \code{L/t}; finite and greater than zero.}
\item{vf}{speed on the final circular orbit in \code{L/t}; finite and greater than zero.}
\item{di}{inclination change in rad; finite, from 0 to 2.}
}
\value{The total speed change in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, or the result is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
