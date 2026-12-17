\name{universal_anomaly}
\alias{universal_anomaly}
\alias{universal_anomaly_f32}
\title{Finds the shared helper coordinate for travel during a time step}
\description{Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

The function \code{universal_anomaly_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
universal_anomaly(r0, rv0, alpha, dt, mu)
universal_anomaly_f32(r0, rv0, alpha, dt, mu)
}
\arguments{
\item{r0}{starting radius in \code{L}; finite and greater than zero.}
\item{rv0}{starting position dot velocity in \code{L^2/t}; any finite value.}
\item{alpha}{reciprocal semi-major axis in \code{1/L}, calculated as \code{2/r0 - speed^2/mu}; any finite value.}
\item{dt}{time step in \code{t}; finite, with either sign or zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{Universal anomaly \code{chi} in \code{sqrt(L)}.}
\section{Errors}{It fails when: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
