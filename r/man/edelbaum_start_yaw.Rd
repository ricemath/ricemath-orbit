\name{edelbaum_start_yaw}
\alias{edelbaum_start_yaw}
\alias{edelbaum_start_yaw_f32}
\title{Gives the first steering angle of a slow transfer with a plane change}
\description{Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

The function \code{edelbaum_start_yaw_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
edelbaum_start_yaw(v0, vf, di)
edelbaum_start_yaw_f32(v0, vf, di)
}
\arguments{
\item{v0}{speed on the start circular orbit in \code{L/t}; finite and greater than zero.}
\item{vf}{speed on the final circular orbit in \code{L/t}; finite and greater than zero.}
\item{di}{inclination change in rad; finite, from 0 to 2.}
}
\value{The yaw angle in rad.}
\section{Errors}{It fails when: An input breaks the limits above, or the result is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
