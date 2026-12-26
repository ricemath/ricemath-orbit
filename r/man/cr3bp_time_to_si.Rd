\name{cr3bp_time_to_si}
\alias{cr3bp_time_to_si}
\alias{cr3bp_time_to_si_f32}
\title{Changes a time from three-body units to seconds}
\description{Changes a time from three-body units to seconds. Use it to read the length of a path.

The function \code{cr3bp_time_to_si_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
cr3bp_time_to_si(t, n)
cr3bp_time_to_si_f32(t, n)
}
\arguments{
\item{t}{time in three-body units; finite.}
\item{n}{angular rate in rad/s; finite and greater than zero.}
}
\value{The time in s.}
\section{Errors}{It fails when: An input breaks the limits above, or the result is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
