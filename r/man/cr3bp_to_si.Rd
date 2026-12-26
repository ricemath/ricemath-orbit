\name{cr3bp_to_si}
\alias{cr3bp_to_si}
\alias{cr3bp_to_si_f32}
\title{Changes a state from three-body units to metres and metres per second}
\description{Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

The function \code{cr3bp_to_si_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
cr3bp_to_si(state, a, n)
cr3bp_to_si_f32(state, a, n)
}
\arguments{
\item{state}{position and velocity in three-body units; finite numbers.}
\item{a}{distance between the bodies in m; finite and greater than zero.}
\item{n}{angular rate in rad/s; finite and greater than zero.}
}
\value{The state in m and m/s.}
\section{Errors}{It fails when: An input breaks the limits above, or a value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
