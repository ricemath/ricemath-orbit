\name{cr3bp_time_from_si}
\alias{cr3bp_time_from_si}
\alias{cr3bp_time_from_si_f32}
\title{Changes a time from seconds to three-body units}
\description{Changes a time from seconds to three-body units. Use it to set the length of an integration.

The function \code{cr3bp_time_from_si_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
cr3bp_time_from_si(t, n)
cr3bp_time_from_si_f32(t, n)
}
\arguments{
\item{t}{time in s; finite.}
\item{n}{angular rate in rad/s; finite and greater than zero.}
}
\value{The time in three-body units.}
\section{Errors}{It fails when: An input breaks the limits above, or the result is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
