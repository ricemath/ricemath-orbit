\name{rendezvous_phase_angle}
\alias{rendezvous_phase_angle}
\alias{rendezvous_phase_angle_f32}
\title{Tells you how far ahead a target must be when a direct two-burn transfer starts}
\description{Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

The function \code{rendezvous_phase_angle_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
rendezvous_phase_angle(r1, r2, mu)
rendezvous_phase_angle_f32(r1, r2, mu)
}
\arguments{
\item{r1}{starting circular radius in \code{L}; finite and greater than zero.}
\item{r2}{target circular radius in \code{L}; finite and greater than zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{Target lead angle in rad, without wrapping; a negative value means the target is behind.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
