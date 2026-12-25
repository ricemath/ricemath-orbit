\name{hill_drift_rate}
\alias{hill_drift_rate}
\alias{hill_drift_rate_f32}
\title{Tells how fast a chaser with a slightly different orbit size slips along the track}
\description{Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

The function \code{hill_drift_rate_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
hill_drift_rate(n, da)
hill_drift_rate_f32(n, da)
}
\arguments{
\item{n}{mean motion of the target in rad/s; finite and greater than zero.}
\item{da}{difference in semi-major axis in \code{L}; finite.}
}
\value{The along-track speed in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, or the result is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
