\name{cr3bp_acceleration}
\alias{cr3bp_acceleration}
\alias{cr3bp_acceleration_f32}
\title{Gives the acceleration of a small body in the rotating frame of two large bodies}
\description{Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

The function \code{cr3bp_acceleration_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
cr3bp_acceleration(r, v, m)
cr3bp_acceleration_f32(r, v, m)
}
\arguments{
\item{r}{position in distance units; three finite numbers, not at a body.}
\item{v}{velocity in the rotating frame; three finite numbers.}
\item{m}{mass ratio; finite, greater than zero and at most 1/2.}
}
\value{The acceleration \code{[ax, ay, az]} in the same units.}
\section{Errors}{It fails when: An input breaks the limits above, or a value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
